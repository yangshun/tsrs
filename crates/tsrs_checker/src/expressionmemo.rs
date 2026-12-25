//! Types of identifiers that are checked again (`Checker::expression_memo`).
//!
//! An argument is checked once for inference and once for applicability, twice more when the call has context
//! sensitive arguments, once per overload and relation, and a function body once for its return type and once as a
//! deferred node. Object literals and functions depend on the pass, but an identifier mostly gives the same type each
//! time, after the same symbol and flow lookups. A property access is not kept: it checks its object, and what another
//! check of an expression changes is not known in general (`effect_free_since`).
//!
//! The memo keeps the type of the last evaluation of such a node when Go, evaluating it again, would compute the same
//! type and change nothing:
//! - the evaluation had no effect (`effect_free_since`), queued no deferred diagnostic and is not the error type. The
//!   marks it sets (referenced symbols and properties, the node's resolved symbol) are the same each time;
//! - the flow memo's frame around it saw no transient state: no loop or resolution in progress, no value read from
//!   `flowTypeCache`, no provisional type (flowmemo.rs). A hit replays the frame's height and flags to the enclosing
//!   frame;
//! - it did not read what differs from pass to pass: the contextual type stack, the inference context stack (a parameter
//!   without a type annotation asks for its function's contextual signature again, `getNarrowedTypeOfSymbol`), or the
//!   check mode, which matters only for a reference whose type has a type variable at its top level
//!   (`getNarrowableTypeForReference`);
//! - no binding pattern is being typed (`contextual_binding_patterns`), the language service blocks nothing, and flow
//!   analysis is neither disabled (after TS2563 every later reference in the function is an error type) nor inlining a
//!   condition (`flow_types_repeat`). None of these may hold for a hit either;
//! - no reachability walk is below a reduce label, and the last reachability answer was not found by chance
//!   (`FlowMemo::last_reachable_by_chance`): the flow walk of another evaluation replaces that answer, which decides
//!   whether the end of a function after `try` and `finally` is reachable. This too has to hold for a hit.
//!
//! `get_type_of_expression` caches the type of an expression if checking it walked the flow graph, so a hit counts the
//! walk it saves. Otherwise `v = { name }` would get another object type at every reference to `v`.
//!
//! `check_expression_ex` still resets the instantiation count around a hit, and the evaluation it stands for left the
//! count at 0. Entries are dropped with the flow memo's (`forget_answers`: a value Go overwrites) and when members are
//! reset, and around `run_without_resolved_signature_caching`, which swaps resolved signatures and types for a language
//! service query. Node handles are not reused while a checker lives (notes/mem-free-leaf-files.md).

use std::cell::Cell;

use crate::flowmemo::{FLAG_COUNT_RESET, FLAG_EFFECTS, FLAG_TYPE_CACHE};
use crate::*;

/// Direct-mapped slots: a repeat follows soon after the first evaluation.
const SLOTS: usize = 1024;

#[derive(Clone, Copy)]
struct Slot {
    node: P<Node>,
    t: P<Type>,
    epoch: u32,
    height: u16,
    /// The evaluation walked the flow graph (`flow_invocation_count`).
    walked: bool,
}

#[derive(Default)]
pub struct ExpressionMemo {
    slots: Vec<Option<Slot>>,
    /// Reads so far of what differs between two evaluations of one node (`note_context_read`).
    context_reads: Cell<u32>,
}

impl ExpressionMemo {
    /// Records a read of the contextual type stack, the inference context stack or the check mode.
    #[inline]
    pub(crate) fn note_context_read(&self) {
        self.context_reads.set(self.context_reads.get().wrapping_add(1));
    }

    pub(crate) fn forget(&mut self) {
        self.slots.clear();
    }
}

impl Checker {
    /// Whether a reference checked now gets the type any other check of it gets, as far as flow analysis goes.
    #[inline]
    pub(crate) fn flow_types_repeat(&self) -> bool {
        !self.flow_analysis_disabled && self.inline_level == 0
    }

    /// Drops the kept types of expressions and contextual types that were computed outside every contextual check.
    pub(crate) fn forget_kept_types(&mut self) {
        self.expression_memo.forget();
        self.settled_contextual_types.clear();
        self.contextual_property_types.clear();
    }

    /// `check` (the type of the identifier `node`), or the type kept from its last evaluation.
    #[inline]
    pub(crate) fn check_expression_memo(
        &mut self,
        node: P<Node>,
        check: impl FnOnce(&mut Self) -> P<Type>,
    ) -> P<Type> {
        if !self.contextual_binding_patterns.is_empty()
            || !self.skip_direct_inference_nodes.is_empty()
            || !self.flow_types_repeat()
            || self.flow_memo.below_reduce_labels != 0
            || self.flow_memo.last_reachable_by_chance
        {
            return check(self);
        }
        if self.expression_memo.slots.is_empty() {
            self.expression_memo.slots.resize(SLOTS, None);
        }
        let index = (node.to_bits() >> 3) % SLOTS;
        if let Some(slot) = self.expression_memo.slots[index]
            && slot.node == node
            && slot.epoch == self.members_reset_epoch
        {
            self.flow_memo.raise_height(slot.height);
            self.flow_memo.add_flags(FLAG_COUNT_RESET);
            self.flow_invocation_count += u32::from(slot.walked);
            return slot.t;
        }
        let mark = self.effect_mark();
        let deferred = self.deferred_diagnostic_callbacks.len();
        let context_reads = self.expression_memo.context_reads.get();
        let frame = self.flow_frame_begin();
        let t = check(self);
        let (taint, height, flags) = self.flow_memo.end_transparent(frame);
        if taint.is_pure()
            && flags & (FLAG_EFFECTS | FLAG_TYPE_CACHE) == 0
            && context_reads == self.expression_memo.context_reads.get()
            && deferred == self.deferred_diagnostic_callbacks.len()
            && t != self.error_type
            && self.effect_free_since(
                EffectMark { flow_walks: self.flow_invocation_count, ..mark },
                None,
            )
        {
            // `forget_answers` may have emptied the slots.
            if let Some(slot) = self.expression_memo.slots.get_mut(index) {
                let walked = self.flow_invocation_count != mark.flow_walks;
                *slot = Some(Slot { node, t, epoch: mark.members_reset_epoch, height, walked });
            }
        }
        t
    }
}
