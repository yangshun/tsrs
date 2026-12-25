//! The second inference walk from a call's contextual type (`TSRS_INFER_REPEAT`, on by default in every mode;
//! docs/DEBUGGING.md, notes/perf-infer-repeat.md).
//!
//! `inferTypeArguments` infers from the contextual type to the signature's return type twice: into the call's inference
//! context, then into a fresh one that becomes the return mapper. Unless an outer call's inferences change the source,
//! both walks have the same source, target and priority and start from empty inferences, so the second one takes the
//! steps of the first again. For a contextual type with a union of N object types and a target with M closely matching
//! ones, that is N x M structural walks, nearly all of which end without a candidate.
//!
//! The inference walk memo (infermemo.rs) cannot answer the second walk: the first one resolves things for the first
//! time, and types it creates outside every cache are created again. But a walk is made of `invokeOnce` visits, and
//! almost all of them do nothing the second time. Go's `visited` map already lets a walk pass over a (source, target)
//! pair it has visited, taking the inference priority the visit ended with. The second walk starts with the entries of
//! the first for the visits that had no effect, so it passes over those pairs at their first occurrence too, and makes
//! only the visits that had one, in the same order.
//!
//! A visit has no effect if, from its start to its end, no type, symbol or signature was created, nothing was
//! instantiated, no expression was checked and no control flow walked, no diagnostic added, no impure union reduction
//! taken, no resolution cycle found, no unfinished state read (whatever taints a flow memo frame, flowmemo.rs), and no
//! inference changed. It then read only finished values from caches that only grow. Its other inputs are the walk's own
//! state (the stacks that `isDeeplyNestedType` looks at, the pairs visited before, the inferences), and the second walk
//! reaches it in the same state, because both walks start alike and every visit with an effect is made again. Neither
//! walk may start while a member table is in progress, which could be read without a taint.
//!
//! `TSRS_INFER_REPEAT=shadow` makes the passed-over visits as well, and panics unless each has no effect and ends with
//! the priority of the first walk. `TSRS_INFER_REPEAT=0` turns it off.

use crate::*;
use std::sync::OnceLock;

/// First walks with fewer visits are not kept: walking them again costs about as much as keeping their map.
const MIN_VISITS: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq)]
enum InferRepeatMode {
    Off,
    On,
    Shadow,
}

fn infer_repeat_mode() -> InferRepeatMode {
    static MODE: OnceLock<InferRepeatMode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("TSRS_INFER_REPEAT").as_deref() {
        Ok("0" | "off") => InferRepeatMode::Off,
        Ok("shadow") => InferRepeatMode::Shadow,
        _ => InferRepeatMode::On,
    })
}

type Visited = FxHashMap<InferenceKey, InferencePriority>;

/// The visits of a first walk that a second one passes over, and the walk's inputs.
pub struct FirstWalk {
    source: P<Type>,
    target: P<Type>,
    type_parameters: Vec<Option<P<Type>>>,
    members_reset_epoch: u32,
    visited: Visited,
}

/// Which of `inferTypeArguments`' two walks from the contextual type is made.
pub enum ReturnTypeWalk<'a> {
    First(&'a mut Option<FirstWalk>),
    Second(Option<FirstWalk>),
}

/// Whether nothing has been inferred into `info` yet, as after `newInferenceInfo`.
fn is_fresh(info: P<InferenceInfo>) -> bool {
    info.priority.get() == InferencePriority::MAX_VALUE
        && info.top_level.get()
        && !info.is_fixed.get()
        && info.implied_arity.get().is_none()
        && info.candidates.is_empty()
        && info.contra_candidates.is_empty()
}

impl Checker {
    /// Changes whenever the checker does something that a visit without effects must not do. Each part only grows.
    #[inline]
    pub(crate) fn infer_visit_effects(&self) -> u32 {
        self.type_count
            .wrapping_add(self.symbol_count)
            .wrapping_add(self.signature_count)
            .wrapping_add(self.total_instantiation_count)
            .wrapping_add(self.expression_checks)
            .wrapping_add(self.diagnostic_adds)
            .wrapping_add(self.union_front_cache.impure)
            .wrapping_add(self.too_complex_reports)
            .wrapping_add(self.resolution_cycles)
            .wrapping_add(self.inference_changes)
            .wrapping_add(self.flow_memo.source_now())
            .wrapping_add(self.flow_memo.taints)
    }

    /// The first walk: `inferFromTypes(n, source, target)`, keeping the visits that had no effect.
    pub(crate) fn infer_first_walk(
        &mut self,
        n: P<InferenceState>,
        source: P<Type>,
        target: P<Type>,
    ) -> Option<FirstWalk> {
        if infer_repeat_mode() == InferRepeatMode::Off
            || self.has_unfinished_members()
            || !self.skip_direct_inference_nodes.is_empty()
            || !n.inferences.borrow().iter().all(|&info| is_fresh(info))
        {
            self.infer_from_types_memo(n, source, target);
            return None;
        }
        let members_reset_epoch = self.members_reset_epoch;
        n.keeps_effects.set(true);
        self.infer_from_types_memo(n, source, target);
        n.keeps_effects.set(false);
        let mut with_effects = n.visits_with_effects.borrow_mut();
        let mut walk = None;
        if n.visited.borrow().len() >= MIN_VISITS && members_reset_epoch == self.members_reset_epoch
        {
            let mut visited = n.visited.take();
            for key in with_effects.iter() {
                visited.remove(key);
            }
            let type_parameters =
                n.inferences.borrow().iter().map(|info| info.type_parameter.get()).collect();
            walk =
                Some(FirstWalk { source, target, type_parameters, members_reset_epoch, visited });
        }
        with_effects.clear();
        walk
    }

    /// The second walk: `inferFromTypes(n, source, target)`, passing over what `first` kept if it had the same inputs.
    pub(crate) fn infer_second_walk(
        &mut self,
        n: P<InferenceState>,
        source: P<Type>,
        target: P<Type>,
        first: Option<FirstWalk>,
    ) {
        if let Some(first) = first
            && first.source == source
            && first.target == target
            && first.members_reset_epoch == self.members_reset_epoch
            && !self.has_unfinished_members()
            && n.inferences.borrow().len() == first.type_parameters.len()
            && n.inferences
                .borrow()
                .iter()
                .zip(&first.type_parameters)
                .all(|(&info, &tp)| is_fresh(info) && info.type_parameter.get() == tp)
        {
            if infer_repeat_mode() == InferRepeatMode::Shadow {
                n.shadow_visited.replace(first.visited);
            } else {
                n.visited.replace(first.visited);
            }
        }
        self.infer_from_types_memo(n, source, target);
        n.shadow_visited.take();
    }

    /// Shadow mode: checks a visit that the second walk would have passed over.
    pub(crate) fn check_repeated_visit(
        &self,
        n: P<InferenceState>,
        key: InferenceKey,
        effects_before: u32,
        priority: InferencePriority,
    ) {
        if let Some(&first) = n.shadow_visited.borrow().get(&key) {
            assert!(
                first == priority && effects_before == self.infer_visit_effects(),
                "TSRS_INFER_REPEAT=shadow: inferring from type {} to type {} again had effects ({}) or ended with priority {priority:?} instead of {first:?}",
                key.source.0,
                key.target.0,
                effects_before != self.infer_visit_effects(),
            );
        }
    }
}
