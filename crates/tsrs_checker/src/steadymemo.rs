//! The steady-state memo (`TSRS_STEADY_MEMO`; docs/DEBUGGING.md): `keyof` of large unions and of mapped types, and
//! whether a mapped type with an `as` clause is generic. Go computes these again at every request. Each time it
//! instantiates the `as` clause for every key, and every instantiation counts toward the TS2589 budget, although after
//! the first times all of them end in cached types.
//!
//! An evaluation is *clean* when it depended on nothing but its key and values that are final:
//! - no member table or base type list was in progress around it (`has_unfinished_members`);
//! - the flow memo's taint frame around it (flowmemo.rs) saw no in-progress, circular or provisional result, and no
//!   control flow walk ran in it;
//! - it added no diagnostic, reported no TS2590, hit no resolution cycle or constraint depth limit, reset no members,
//!   took no impure union reduction (unioncache.rs), checked no expression (which resets the instantiation count) and
//!   did not return `errorType`;
//! - it neither read, wrote nor cleared the cache of a type mapper that was active when it began: a hit there is not
//!   counted, so its count would depend on the caller.
//!
//! What a clean evaluation computes is either cached for good on the way or computed from final values each time. So the
//! next evaluation with the same key takes the same path and finds in the caches what the first one stored there. If it
//! is clean too, creates no type, symbol or signature, resolves no members and counts as many instantiations as the one
//! before, it is *steady*: it read only finished values and wrote nothing, so every later evaluation repeats it step by
//! step. Only the second of two such evaluations is stored. The types and their order are therefore Go's: a hit skips
//! only an evaluation that would have created none.
//!
//! The rest of what an evaluation does, or depends on, is replayed or tested at each hit:
//! - The instantiation counts grow by what the evaluation counted. If that would reach the limit the evaluation runs, so
//!   TS2589 is reported where Go reports it.
//! - An evaluation fails at 100 nested instantiations, and a base constraint at 100 nested conditional types. The entry
//!   holds the depths it was evaluated at, and is used only at those depths or shallower ones, where it cannot reach a
//!   limit it did not reach then. A deeper evaluation that succeeds replaces the entry. An evaluation that counted N
//!   instantiations nested at most N, so it is also used wherever N more stay below the first limit.
//! - An instantiation with an active mapper may be answered from that mapper's cache without being counted. The entry
//!   lists the mappers the evaluation made active, and is not used while one of them is active already.
//! - Cached relation results can mark the variance being computed as unmeasurable or unreliable
//!   (`Checker::reliability_flags`): the entry holds the marks the evaluation made, and a hit makes them again.
//! - When members are reset or a cached type is replaced (`forget_indexed_access_memo`, `forget_answers`) the memo is
//!   emptied, and evaluations in progress are not stored.
//!
//! `--fast` uses it too, in place of two older caches with looser rules (notes/perf-steady-memo.md).
//!
//! `TSRS_STEADY_MEMO=shadow` evaluates at every hit as well and panics unless the evaluation is steady with the stored
//! answer, count and marks. `TSRS_STEADY_MEMO=0` turns the memo off. `TSRS_STEADY_MEMO_STATS=1` prints the totals on
//! stderr at exit.

use crate::checker_13::EffectMark;
use crate::flowmemo::FlowFrame;
use crate::*;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Off,
    On,
    Shadow,
}

fn mode_from_env() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("TSRS_STEADY_MEMO").as_deref() {
        Ok("0" | "off") => Mode::Off,
        Ok("shadow") => Mode::Shadow,
        _ => Mode::On,
    })
}

fn stats_on() -> bool {
    static STATS: OnceLock<bool> = OnceLock::new();
    *STATS.get_or_init(|| {
        mode_from_env() != Mode::Off
            && (mode_from_env() == Mode::Shadow
                || std::env::var("TSRS_STEADY_MEMO_STATS").is_ok_and(|v| !v.is_empty() && v != "0"))
    })
}

/// What a lookup or an evaluation came to, for the totals.
#[derive(Clone, Copy)]
enum Event {
    Hit,
    Skipped,
    Stored,
    Unfinished,
    Tainted,
    Effects,
    OuterMapper,
    NotSteady,
    AtLimit,
    Deeper,
    ActiveMapper,
}
/// Within this many recordings an evaluation is not recorded. A type that recurses until its 5,000,000 instantiations are
/// used up can nest a million evaluations, and the stack has room for not much more than those.
const MAX_NESTED_RECORDINGS: u32 = 32;

const EVENTS: usize = Event::ActiveMapper as usize + 1;
const EVENT_NAMES: [&str; EVENTS] = [
    "hits",
    "instantiations skipped",
    "stored",
    "not stored: unfinished members",
    "not stored: tainted",
    "not stored: effects",
    "not stored: outer mapper",
    "seen, not steady yet",
    "not used: near the instantiation limit",
    "not used: nested deeper",
    "not used: mapper active",
];
static TOTALS: [[AtomicU64; EVENTS]; 3] = [const { [const { AtomicU64::new(0) }; EVENTS] }; 3];

/// What is memoized; with the type, an entry's key.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SteadyKind {
    /// `keyof` of a union, by the index flags.
    KeyofUnion(IndexFlags),
    /// `keyof` of a mapped type, by the index flags.
    KeyofMapped(IndexFlags),
    /// `is_generic_mapped_type`.
    GenericMapped,
}

impl SteadyKind {
    fn key(self, t: P<Type>) -> u64 {
        let low = match self {
            SteadyKind::KeyofUnion(flags) | SteadyKind::KeyofMapped(flags) => flags.bits(),
            SteadyKind::GenericMapped => 15,
        };
        debug_assert!(low < 16);
        (u64::from(t.id.0) << 4) | u64::from(low)
    }

    fn index(self) -> usize {
        match self {
            SteadyKind::KeyofUnion(_) => 0,
            SteadyKind::KeyofMapped(_) => 1,
            SteadyKind::GenericMapped => 2,
        }
    }
}

/// An evaluation's answer: a type, or for a yes-or-no question whether there is one.
type Answer = Option<P<Type>>;

/// A steady evaluation (see the module comment).
struct Steady {
    answer: Answer,
    instantiations: u32,
    /// `instantiation_stack.len()` and `conditional_constraint_depth` when it ran.
    depth: u32,
    constraint_depth: u32,
    reliability: RelationComparisonResult,
    /// The mappers it made active, sorted by address. A mapper made for the evaluation is freed after it, and its
    /// address may be used again: the entry is then not used while the new mapper is active, which is only slower.
    mappers: Box<[P<TypeMapper>]>,
}

enum Slot {
    /// One clean evaluation, which may have filled caches.
    Seen {
        answer: Answer,
        instantiations: u32,
    },
    Steady(Box<Steady>),
}

pub struct SteadyMemo {
    mode: Mode,
    stats: bool,
    entries: FxHashMap<u64, Slot>,
    /// Evaluations being measured.
    recording: u32,
    /// While `recording`, the mappers made active since the outermost measured evaluation began.
    mappers: Vec<P<TypeMapper>>,
    /// The lowest position in `active_mappers` that an instantiation found its mapper at since the innermost measured
    /// evaluation began.
    pub(crate) lowest_mapper: usize,
    /// Calls of `clear_active_mapper_caches` while a mapper was active (wrapping).
    pub(crate) mapper_cache_clears: u32,
}

impl SteadyMemo {
    pub(crate) fn new() -> Self {
        SteadyMemo {
            mode: mode_from_env(),
            stats: stats_on(),
            entries: FxHashMap::default(),
            recording: 0,
            mappers: Vec::new(),
            lowest_mapper: usize::MAX,
            mapper_cache_clears: 0,
        }
    }

    pub(crate) fn forget(&mut self) {
        self.entries.clear();
    }

    #[inline]
    pub(crate) fn note_active_mapper(&mut self, mapper: P<TypeMapper>) {
        if self.recording != 0 {
            self.mappers.push(mapper);
        }
    }

    #[inline]
    fn count(&self, kind: SteadyKind, event: Event, n: u64) {
        if self.stats {
            // Relaxed: a statistic, read once at exit after the checker threads are joined.
            TOTALS[kind.index()][event as usize].fetch_add(n, Ordering::Relaxed);
        }
    }
}

/// The checker's state before a measured evaluation.
struct Recording {
    mark: EffectMark,
    created: u32,
    expression_checks: u32,
    members_resolving_gen: u32,
    mapper_cache_clears: u32,
    reliability: RelationComparisonResult,
    active_mappers: usize,
    /// `SteadyMemo::lowest_mapper` of the evaluation around this one.
    lowest_around: usize,
    mappers: usize,
    frame: FlowFrame,
}

/// What a clean evaluation did.
struct Measured {
    instantiations: u32,
    /// It created no type, symbol or signature and resolved no members.
    wrote_nothing: bool,
    reliability: RelationComparisonResult,
}

impl Checker {
    fn created_for_steady_memo(&self) -> u32 {
        self.type_count.wrapping_add(self.symbol_count).wrapping_add(self.signature_count)
    }

    fn begin_steady_recording(&mut self) -> Recording {
        let memo = &mut self.steady_memo;
        memo.recording += 1;
        let lowest_around = std::mem::replace(&mut memo.lowest_mapper, usize::MAX);
        let (mappers, mapper_cache_clears) = (memo.mappers.len(), memo.mapper_cache_clears);
        Recording {
            mark: self.effect_mark(),
            created: self.created_for_steady_memo(),
            expression_checks: self.expression_checks,
            members_resolving_gen: self.members_resolving_gen,
            mapper_cache_clears,
            reliability: std::mem::replace(
                &mut self.reliability_flags,
                RelationComparisonResult::None,
            ),
            active_mappers: self.active_mappers.len(),
            lowest_around,
            mappers,
            frame: self.flow_frame_begin(),
        }
    }

    /// Ends a measured evaluation; `None` if it was not clean. The mappers it made active are left at the end of
    /// `SteadyMemo::mappers`, from `Recording::mappers`, sorted.
    fn end_steady_recording(
        &mut self,
        kind: SteadyKind,
        r: &Recording,
        answer: Answer,
    ) -> Option<Measured> {
        let (taint, height, flags) = self.flow_memo.end_transparent(r.frame);
        let reliability = self.reliability_flags;
        self.reliability_flags |= r.reliability;
        let memo = &mut self.steady_memo;
        memo.recording -= 1;
        let found_outer = memo.lowest_mapper < r.active_mappers;
        let cleared = memo.mapper_cache_clears != r.mapper_cache_clears;
        memo.lowest_mapper = memo.lowest_mapper.min(r.lowest_around);
        // Keep the list short for the evaluations around this one: many instantiations share a mapper.
        memo.mappers[r.mappers..].sort_unstable();
        let mut kept = r.mappers;
        for i in r.mappers..memo.mappers.len() {
            if i == r.mappers || memo.mappers[i] != memo.mappers[kept - 1] {
                memo.mappers[kept] = memo.mappers[i];
                kept += 1;
            }
        }
        memo.mappers.truncate(kept);

        let after = self.effect_mark();
        let instantiations = after.instantiation_count.wrapping_sub(r.mark.instantiation_count);
        let same = EffectMark {
            type_count: r.mark.type_count,
            instantiation_count: r.mark.instantiation_count.wrapping_add(instantiations),
            total_instantiation_count: r
                .mark
                .total_instantiation_count
                .wrapping_add(instantiations),
            ..r.mark
        };
        let effects = EffectMark { type_count: r.mark.type_count, ..after } != same
            || self.expression_checks != r.expression_checks
            || self.instantiation_count >= INSTANTIATION_LIMIT
            || answer == Some(self.error_type);
        let tainted = !taint.is_pure()
            || height != 0
            || flags & (crate::flowmemo::FLAG_TYPE_CACHE | crate::flowmemo::FLAG_COUNT_RESET) != 0;
        let event = if self.has_unfinished_members() {
            Event::Unfinished
        } else if tainted {
            Event::Tainted
        } else if effects {
            Event::Effects
        } else if found_outer || cleared {
            Event::OuterMapper
        } else {
            return Some(Measured {
                instantiations,
                wrote_nothing: self.created_for_steady_memo() == r.created
                    && self.members_resolving_gen == r.members_resolving_gen,
                reliability,
            });
        };
        self.steady_memo.count(kind, event, 1);
        None
    }

    /// The steady entry for `key`, if this caller may use it. Makes its counts, marks and mappers those of the caller.
    #[inline]
    fn use_steady_entry(&mut self, kind: SteadyKind, key: u64) -> Option<Answer> {
        let Some(Slot::Steady(entry)) = self.steady_memo.entries.get(&key) else {
            return None;
        };
        let unused = if self.instantiation_count.saturating_add(entry.instantiations)
            >= INSTANTIATION_LIMIT
        {
            Event::AtLimit
        } else if self.instantiation_stack.len() > entry.depth as usize
            && self.instantiation_stack.len() + entry.instantiations as usize
                >= INSTANTIATION_DEPTH_LIMIT
            || self.conditional_constraint_depth > entry.constraint_depth
        {
            Event::Deeper
        } else if self.active_mappers.iter().any(|m| entry.mappers.binary_search(m).is_ok()) {
            Event::ActiveMapper
        } else {
            self.instantiation_count += entry.instantiations;
            self.total_instantiation_count += entry.instantiations;
            self.reliability_flags |= entry.reliability;
            let (answer, instantiations) = (entry.answer, entry.instantiations);
            if self.steady_memo.recording != 0 {
                // The mappers count as the measured evaluation's own.
                self.steady_memo.mappers.extend_from_slice(&entry.mappers);
            }
            self.steady_memo.count(kind, Event::Hit, 1);
            self.steady_memo.count(kind, Event::Skipped, u64::from(instantiations));
            return Some(answer);
        };
        self.steady_memo.count(kind, unused, 1);
        None
    }

    /// `evaluate`, which must depend on nothing but `t`, `kind` and the checker's state, through the memo.
    pub(crate) fn steady_memoized(
        &mut self,
        kind: SteadyKind,
        t: P<Type>,
        evaluate: impl Fn(&mut Checker) -> Answer,
    ) -> Answer {
        if self.steady_memo.mode == Mode::Off
            || self.is_inference_partially_blocked
            || !self.skip_direct_inference_nodes.is_empty()
        {
            return evaluate(self);
        }
        let key = kind.key(t);
        if self.steady_memo.mode == Mode::Shadow {
            return self.steady_memoized_shadow(kind, key, t, evaluate);
        }
        if let Some(answer) = self.use_steady_entry(kind, key) {
            return answer;
        }
        // Without another frame if nothing is recorded: this can recurse until the instantiations are used up.
        if self.steady_memo.recording >= MAX_NESTED_RECORDINGS || !self.can_record_for_steady_memo()
        {
            return evaluate(self);
        }
        self.evaluate_for_steady_memo(kind, key, evaluate)
    }

    fn can_record_for_steady_memo(&self) -> bool {
        !self.has_unfinished_members() && self.instantiation_count < INSTANTIATION_LIMIT
    }

    /// Not inlined: its frame is larger than those of the evaluation.
    #[inline(never)]
    fn evaluate_for_steady_memo(
        &mut self,
        kind: SteadyKind,
        key: u64,
        evaluate: impl Fn(&mut Checker) -> Answer,
    ) -> Answer {
        let depth = self.instantiation_stack.len() as u32;
        let constraint_depth = self.conditional_constraint_depth;
        let r = self.begin_steady_recording();
        let answer = evaluate(self);
        let measured = self.end_steady_recording(kind, &r, answer);
        let memo = &mut self.steady_memo;
        if let Some(m) = measured {
            let before = match memo.entries.get(&key) {
                Some(Slot::Seen { answer, instantiations }) => Some((*answer, *instantiations)),
                Some(Slot::Steady(s)) => Some((s.answer, s.instantiations)),
                None => None,
            };
            let slot = if m.wrote_nothing && before == Some((answer, m.instantiations)) {
                memo.count(kind, Event::Stored, 1);
                Slot::Steady(Box::new(Steady {
                    answer,
                    instantiations: m.instantiations,
                    depth,
                    constraint_depth,
                    reliability: m.reliability,
                    mappers: memo.mappers[r.mappers..].into(),
                }))
            } else {
                memo.count(kind, Event::NotSteady, 1);
                Slot::Seen { answer, instantiations: m.instantiations }
            };
            memo.entries.insert(key, slot);
        }
        if memo.recording == 0 {
            memo.mappers.clear();
        }
        answer
    }

    /// Shadow mode: evaluates at a hit as well, and panics unless the evaluation is the stored one.
    #[cold]
    fn steady_memoized_shadow(
        &mut self,
        kind: SteadyKind,
        key: u64,
        t: P<Type>,
        evaluate: impl Fn(&mut Checker) -> Answer,
    ) -> Answer {
        let counts = (self.instantiation_count, self.total_instantiation_count);
        let reliability = self.reliability_flags;
        let Some(stored) = self.use_steady_entry(kind, key) else {
            if !self.can_record_for_steady_memo() {
                return evaluate(self);
            }
            return self.evaluate_for_steady_memo(kind, key, evaluate);
        };
        let stored_counts = (self.instantiation_count, self.total_instantiation_count);
        let stored_reliability = self.reliability_flags;
        (self.instantiation_count, self.total_instantiation_count) = counts;
        self.reliability_flags = reliability;
        let mark = self.effect_mark();
        let created = self.created_for_steady_memo();
        let generation = self.members_resolving_gen;
        let clears = self.steady_memo.mapper_cache_clears;
        let answer = evaluate(self);
        let wrote = self.created_for_steady_memo() != created
            || self.members_resolving_gen != generation
            || self.steady_memo.mapper_cache_clears != clears
            || self.effect_mark()
                != EffectMark {
                    instantiation_count: stored_counts.0,
                    total_instantiation_count: stored_counts.1,
                    ..mark
                };
        assert!(
            answer == stored && !wrote && self.reliability_flags == stored_reliability,
            "TSRS_STEADY_MEMO=shadow: kind {} of type {}: answer {:?} (stored {:?}), created {}, resolved members {}, instantiations {} -> {} (stored {}), marks {:?} (stored {:?})",
            kind.index(),
            t.id.0,
            answer.map(|t| t.id.0),
            stored.map(|t| t.id.0),
            self.created_for_steady_memo().wrapping_sub(created),
            self.members_resolving_gen != generation,
            counts.0,
            self.instantiation_count,
            stored_counts.0,
            self.reliability_flags,
            stored_reliability
        );
        answer
    }

    /// Prints the process totals when `TSRS_STEADY_MEMO_STATS` is set or in shadow mode (call at exit).
    pub fn steady_memo_finish() {
        if !stats_on() {
            return;
        }
        for (kind, totals) in ["keyof union", "keyof mapped", "generic mapped"].iter().zip(&TOTALS)
        {
            let list: Vec<String> = EVENT_NAMES
                .iter()
                .zip(totals)
                // Relaxed: read at exit, after the checker threads that counted were joined.
                .map(|(name, n)| format!("{name} {}", n.load(Ordering::Relaxed)))
                .collect();
            eprintln!("tsrs: steady memo, {kind}: {}", list.join(", "));
        }
    }
}
