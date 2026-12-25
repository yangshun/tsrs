//! Answers kept with each entry of the contextual type stack (`contextual_infos`).
//!
//! While an object, array or JSX attribute literal is checked, every member asks two to four times for its contextual
//! type (`isConstContext`, `checkExpressionForMutableLocation`, `pushCachedContextualType`), and each request computes
//! the literal's apparent contextual type and looks the member up in it again; `isConstContext` also climbs through
//! every enclosing literal. The entry the literal pushed keeps the literal's apparent contextual type, whether it is in
//! a const context, and the contextual type of the member asked about last.
//!
//! An answer is kept only when computing it had no effect that a repeat could have (`effect_free_since`: no type
//! created, nothing instantiated, no diagnostic, no resolution cycle, no unfinished members). Go computes it again, reads
//! the same finished state, gets the same answer and charges nothing, so skipping the repeat changes neither the types
//! created nor the TS2589 budget. If computing it checked an expression, which resets the instantiation count, the
//! answer is used only while the count is 0. An answer that instantiates (a contextual type with type
//! parameters under a return mapper) is computed every time.
//!
//! What the answers depend on besides finished state cannot change while they are used: the entries below on the
//! contextual type stack; the inference contexts around the literal, because answers are kept and used only at the
//! depth of `inference_context_infos` the literal itself is checked at, where the stack holds the same contexts, whose
//! return mappers are set before any argument is checked; and member tables and cached types: `members_reset_epoch`
//! changes when members are reset or a cached type is replaced by the outer one of two nested computations.
//! `find_contextual_node` picks the entry, so a literal that is checked again while an outer check of it is on the stack
//! reads the outer entry, as every request does.
//!
//! The deferred checks ask with both stacks empty (`checkContextualDeprecations` of every literal, the contextual
//! signatures of function bodies), and each request climbs through all enclosing literals. A small direct-mapped table
//! keeps those answers by node and flags under the same rule. Node handles are not reused while a checker lives
//! (notes/mem-free-leaf-files.md), so a slot never answers for another node. The table is dropped where resolved
//! signatures are swapped for a language service query (`forget_kept_types`).

use crate::*;

/// Slots of `settled_contextual_types`: enough for the literals around the ones checked now.
const SETTLED_SLOTS: usize = 256;

/// tsrs-only: `get_apparent_type_of_contextual_type` of a node, asked outside every contextual check.
#[derive(Clone, Copy)]
pub struct SettledContextualType {
    node: P<Node>,
    context_flags: ContextFlags,
    epoch: u32,
    apparent: Kept<Option<P<Type>>>,
}

/// An answer that may be used again.
#[derive(Clone, Copy)]
pub struct Kept<T> {
    answer: T,
    /// Computing it checked an expression, which resets the instantiation count.
    checked: bool,
}

impl Checker {
    #[inline]
    pub(crate) fn push_contextual_memo(&mut self) {
        self.contextual_memos.push(ContextualMemo {
            inference_depth: self.inference_context_infos.len() as u32,
            epoch: self.members_reset_epoch,
            apparent: None,
            element: None,
            const_context: None,
        });
    }

    /// The entry that keeps answers about `literal` (an object or array literal or a JSX attribute list), if it is on
    /// the stack and its answers apply now. The attributes of an opening element are pushed as the whole element.
    #[inline]
    pub(crate) fn contextual_memo_index(&mut self, literal: P<Node>) -> Option<usize> {
        let index = match literal.kind() {
            Kind::ObjectLiteralExpression | Kind::ArrayLiteralExpression => {
                self.find_contextual_node(literal, true)?
            }
            Kind::JsxAttributes => {
                if let Some(index) = self.find_contextual_node(literal, true) {
                    index
                } else {
                    let parent = literal.parent().unwrap();
                    if !tsrs_ast::is_jsx_opening_element(parent) {
                        return None;
                    }
                    self.find_contextual_node(parent.parent().unwrap(), true)?
                }
            }
            _ => return None,
        };
        let memo = &mut self.contextual_memos[index];
        if memo.inference_depth as usize != self.inference_context_infos.len() {
            return None;
        }
        if memo.epoch != self.members_reset_epoch {
            memo.epoch = self.members_reset_epoch;
            memo.apparent = None;
            memo.element = None;
            memo.const_context = None;
        }
        Some(index)
    }

    /// Runs `compute`; also returns the answer to keep, if it may be kept.
    #[inline]
    pub(crate) fn compute_repeatable<T: Copy>(
        &mut self,
        compute: impl FnOnce(&mut Self) -> T,
    ) -> (T, Option<Kept<T>>) {
        let mut mark = self.effect_mark();
        let expression_checks = self.expression_checks;
        let frame = self.flow_frame_begin();
        let answer = compute(self);
        let (taint, height, flags) = self.flow_memo.end_transparent(frame);
        let checked = self.expression_checks != expression_checks;
        if checked && self.instantiation_count == 0 {
            mark.instantiation_count = 0; // the check may have reset it (`use_kept`)
        }
        // At height 0 there is no walk depth to replay to the enclosing frame.
        let repeatable = self.effect_free_since(mark, None)
            && (!checked || self.flow_types_repeat())
            && height == 0
            && taint.is_pure()
            && flags & (crate::flowmemo::FLAG_EFFECTS | crate::flowmemo::FLAG_TYPE_CACHE) == 0;
        (answer, repeatable.then_some(Kept { answer, checked }))
    }

    /// The kept answer if it stands for a repeat made now. When computing it checked an expression, a repeat may reset
    /// the instantiation count too, or find that expression's type cached and leave the count alone: both are the same
    /// only at 0.
    #[inline]
    pub(crate) fn use_kept<T: Copy>(&mut self, kept: Kept<T>) -> Option<T> {
        if kept.checked {
            if self.instantiation_count != 0 || !self.flow_types_repeat() {
                return None;
            }
            self.expression_checks = self.expression_checks.wrapping_add(1);
            self.flow_memo.add_flags(crate::flowmemo::FLAG_COUNT_RESET);
        }
        Some(kept.answer)
    }

    /// `get_apparent_type_of_contextual_type` with nothing on the contextual type stack or the inference context
    /// stack: the answer depends on finished state alone, so it is kept for the rest of the check.
    pub(crate) fn get_apparent_type_of_contextual_type_settled(
        &mut self,
        node: P<Node>,
        context_flags: ContextFlags,
    ) -> Option<P<Type>> {
        let slot = (node.to_bits() >> 3) % SETTLED_SLOTS;
        if self.settled_contextual_types.is_empty() {
            self.settled_contextual_types.resize(SETTLED_SLOTS, None);
        }
        let epoch = self.members_reset_epoch;
        if let Some(settled) = self.settled_contextual_types[slot]
            && settled.node == node
            && settled.context_flags == context_flags
            && settled.epoch == epoch
            && let Some(apparent) = self.use_kept(settled.apparent)
        {
            return apparent;
        }
        let (apparent, kept) = self.compute_repeatable(|c| {
            c.get_apparent_type_of_contextual_type_worker(node, context_flags)
        });
        if let Some(kept) = kept {
            self.settled_contextual_types[slot] =
                Some(SettledContextualType { node, context_flags, epoch, apparent: kept });
        }
        apparent
    }

    /// `get_apparent_type_of_contextual_type(literal, ContextFlags::None)`; `index` is its `contextual_memo_index`.
    pub(crate) fn get_apparent_type_of_contextual_type_memo(
        &mut self,
        literal: P<Node>,
        index: usize,
    ) -> Option<P<Type>> {
        if let Some((node, kept)) = self.contextual_memos[index].apparent
            && node == literal
            && let Some(apparent) = self.use_kept(kept)
        {
            return apparent;
        }
        let (apparent, kept) = self.compute_repeatable(|c| {
            c.get_apparent_type_of_contextual_type_worker(literal, ContextFlags::None)
        });
        if let Some(kept) = kept {
            self.contextual_memos[index].apparent = Some((literal, kept));
        }
        apparent
    }

    /// The contextual type of `element`, a member of a literal: `compute`, or the answer kept from the last request.
    #[inline]
    pub(crate) fn get_contextual_type_for_element_memo(
        &mut self,
        element: P<Node>,
        context_flags: ContextFlags,
        compute: impl FnOnce(&mut Self) -> Option<P<Type>>,
    ) -> Option<P<Type>> {
        if context_flags != ContextFlags::None {
            return compute(self);
        }
        let Some(index) = self.contextual_memo_index(element.parent().unwrap()) else {
            return compute(self);
        };
        if let Some((node, kept)) = self.contextual_memos[index].element
            && node == element
            && let Some(t) = self.use_kept(kept)
        {
            return t;
        }
        let (t, kept) = self.compute_repeatable(compute);
        if let Some(kept) = kept {
            self.contextual_memos[index].element = Some((element, kept));
        }
        t
    }

    /// `is_const_context` of the object or array literal whose entry was just pushed.
    pub(crate) fn is_const_context_of_literal(&mut self, literal: P<Node>) -> bool {
        let Some(index) = self.contextual_memo_index(literal) else {
            return self.is_const_context(literal);
        };
        if let Some(kept) = self.contextual_memos[index].const_context
            && let Some(is_const_context) = self.use_kept(kept)
        {
            return is_const_context;
        }
        let (is_const_context, kept) = self.compute_repeatable(|c| c.is_const_context(literal));
        if kept.is_some() {
            self.contextual_memos[index].const_context = kept;
        }
        is_const_context
    }

    /// `is_const_context(node)` when `node` is a literal on the stack that has answered it.
    #[inline]
    pub(crate) fn known_const_context(&mut self, node: P<Node>) -> Option<bool> {
        if !matches!(node.kind(), Kind::ObjectLiteralExpression | Kind::ArrayLiteralExpression) {
            return None;
        }
        let index = self.contextual_memo_index(node)?;
        let kept = self.contextual_memos[index].const_context?;
        self.use_kept(kept)
    }
}
