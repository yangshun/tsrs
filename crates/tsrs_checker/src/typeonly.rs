//! tsrs-only: the type of a declaration without a check of the arguments that cannot change it
//! (notes/perf-type-only-evaluation.md).
//!
//! A checker that needs the type of `const x = f(...)` or of a function without a return type annotation, in a file that
//! another checker checks, evaluates its initializer or its `return` expressions. In Go that checks every argument of
//! every call in them, and what the arguments refer to in turn, though most of it cannot change the type: a call of a
//! function with one signature that is not generic has that signature's return type whatever its arguments are. With
//! several checkers each of them repeats that work. (Go makes the same shortcut for an initializer that is itself such a
//! call: `getQuickTypeOfExpression`.)
//!
//! While `Checker::type_only` is set, `resolve_call` returns the signature of such a call at once, unless it matters when
//! the arguments are evaluated (`must_be_evaluated`). In the file that is being checked nothing is left out, so every
//! diagnostic is reported, by the checker of its file and once.
//!
//! It matters only where Go reads something that is still being computed and keeps an answer made from it:
//! - What it finds for a variable at a loop depends on where that is asked for first (`flowLoopCache`). In a loop that
//!   assigns `saved = state` and `state = saved` the type of `saved` lacks a part if it is computed while that of
//!   `state` is. An argument can be the first to ask for the return type of a function with a loop.
//! - In a circle of declarations the one that is asked for first gets the error, and the others another type.
//! - An error that is found while a message about another one is made can be thrown away (`MAX_SERIALIZATION_LEVEL`).
//!
//! So an argument is evaluated as in Go if the graph of the statements says that it can lead back to its own declaration
//! or to a loop in the file that is being checked (statementgraph.rs), or if its file is checked after that one. A checker
//! that comes to a file of the same import circle later evaluates first what it left out and leads to a loop in there
//! (`check_postponed`). What the names do not tell is noticed when it happens: the `note_` functions are called where Go
//! reads something unfinished. If something that was left out leads there, a fresh checker takes over that leaves out less
//! (`must_be_replaced`).
//!
//! This changes the order of the questions, so only the canonical checker history has it.

use crate::postponed::Postponed;
use crate::statementgraph::{Reached, ReachedFiles};
use crate::thrownaway::{get_symbols_in, get_types_in, get_types_of_mapper};
use crate::*;
use std::sync::OnceLock;

/// What a checker may leave out. Each level allows what the ones before it do.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LeaveOut {
    /// Nothing, as in Go.
    Nothing,
    /// What a file outside of its import circle asks for.
    OutsideCircles,
    /// Also what a file of its import circle asks for.
    Everywhere,
}

/// `TSRS_TYPE_ONLY`: `0` leaves no argument out, and `outside` leaves nothing out that a file of the same import circle
/// asks for, for a comparison. `again` replaces each checker once it has left something out, to test that. `log` prints on
/// stderr when one is replaced.
fn setting() -> &'static str {
    static SETTING: OnceLock<String> = OnceLock::new();
    SETTING.get_or_init(|| std::env::var("TSRS_TYPE_ONLY").unwrap_or_default())
}

/// What a checker leaves out, and what it has left out: arguments, and the evaluation of declarations whose types come
/// from other checkers (sharedresults.rs).
pub struct LeftOut {
    pub(crate) allowed: LeaveOut,
    arguments: bool,
    /// Whether the current pass can replace the checker (`Checker::set_replaceable`). If not, it leaves out nothing.
    is_replaceable: bool,
    /// The files that the things can lead to that it has left out. For an import circle with files that have asked for
    /// them, `inside` knows more.
    pub(crate) files: ReachedFiles,
    /// The statements that those things can lead to that it has left out for files of their import circle.
    pub(crate) inside: Reached,
    /// By the first file of each import circle: what it has left out there.
    pub(crate) postponed: FxHashMap<P<SourceFile>, Postponed>,
    /// Calls in the current file whose arguments were left out, and that its check evaluates in their places.
    pub(crate) in_place: Vec<P<Node>>,
    /// What the replacement of the checker may leave out, if it needs one (`Checker::must_be_replaced`).
    replacement: Option<LeaveOut>,
    /// The files with something that it has found and Go would perhaps not find.
    in_doubt: Vec<P<SourceFile>>,
    /// A file that a fresh checker has to check (`SourceFileLinks::must_be_first`), and what it has to check before.
    checked_before: Option<(P<SourceFile>, Vec<P<SourceFile>>)>,
    /// The number of errors found for later files before the current file.
    cross_file_diagnostics: usize,
    /// Whether something may be left out, or the files may be checked in another order than in Go.
    is_canonical: bool,
}

/// Whether `error` is reported where something is needed for the first time: a type with a circle in it, a tuple that is
/// too large, the type that `await` gives for a union, or a module that the compiled code imports. (So are errors about
/// types that are too deep or too complex. But they depend on more, and to replace a checker for one costs more than it is
/// worth: docs/USAGE.md, "Side effects".)
pub fn is_reported_where_first_asked(error: P<Diagnostic>) -> bool {
    use tsrs_diagnostics as diagnostics;
    [
        &diagnostics::INSTANTIATIONS_OF_TYPE_0_APPEAR_INFINITELY_CIRCULAR,
        &diagnostics::INSTANTIATIONS_OF_THE_FOLLOWING_TYPES_APPEAR_INFINITELY_CIRCULAR_COLON_0,
        &diagnostics::EXPRESSION_PRODUCES_A_TUPLE_TYPE_THAT_IS_TOO_LARGE_TO_REPRESENT,
        &diagnostics::TYPE_PRODUCES_A_TUPLE_TYPE_THAT_IS_TOO_LARGE_TO_REPRESENT,
        &diagnostics::THE_RETURN_TYPE_OF_AN_ASYNC_FUNCTION_MUST_EITHER_BE_A_VALID_PROMISE_OR_MUST_NOT_CONTAIN_A_CALLABLE_THEN_MEMBER,
        &diagnostics::TYPE_IS_REFERENCED_DIRECTLY_OR_INDIRECTLY_IN_THE_FULFILLMENT_CALLBACK_OF_ITS_OWN_THEN_METHOD,
        &diagnostics::TYPE_OF_AWAIT_OPERAND_MUST_EITHER_BE_A_VALID_PROMISE_OR_MUST_NOT_CONTAIN_A_CALLABLE_THEN_MEMBER,
        &diagnostics::TYPE_OF_ITERATED_ELEMENTS_OF_A_YIELD_ASTERISK_OPERAND_MUST_EITHER_BE_A_VALID_PROMISE_OR_MUST_NOT_CONTAIN_A_CALLABLE_THEN_MEMBER,
        &diagnostics::TYPE_OF_YIELD_OPERAND_IN_AN_ASYNC_GENERATOR_MUST_EITHER_BE_A_VALID_PROMISE_OR_MUST_NOT_CONTAIN_A_CALLABLE_THEN_MEMBER,
        &diagnostics::TYPE_OF_PROPERTY_0_CIRCULARLY_REFERENCES_ITSELF_IN_MAPPED_TYPE_1,
        &diagnostics::THIS_SYNTAX_REQUIRES_AN_IMPORTED_HELPER_BUT_MODULE_0_CANNOT_BE_FOUND,
        &diagnostics::THIS_SYNTAX_REQUIRES_AN_IMPORTED_HELPER_NAMED_1_WHICH_DOES_NOT_EXIST_IN_0_CONSIDER_UPGRADING_YOUR_VERSION_OF_0,
        &diagnostics::THIS_SYNTAX_REQUIRES_AN_IMPORTED_HELPER_NAMED_1_WITH_2_PARAMETERS_WHICH_IS_NOT_COMPATIBLE_WITH_THE_ONE_IN_0_CONSIDER_UPGRADING_YOUR_VERSION_OF_0,
        &diagnostics::THIS_JSX_TAG_REQUIRES_THE_MODULE_PATH_0_TO_EXIST_BUT_NONE_COULD_BE_FOUND_MAKE_SURE_YOU_HAVE_TYPES_FOR_THE_APPROPRIATE_PACKAGE_INSTALLED,
    ]
    .iter()
    .any(|message| message.code() == error.code())
}

/// What an answer that is kept for good is about.
pub struct Subject {
    declaration: P<Node>,
    /// For an instance of a generic declaration: the symbols of the types that it is made of. Who asks for it must know
    /// all of them.
    made_of: Vec<P<Symbol>>,
}

impl From<P<Node>> for Subject {
    fn from(declaration: P<Node>) -> Self {
        Self { declaration, made_of: Vec::new() }
    }
}

/// What an answer about `entity` is about, for each of its declarations.
pub fn get_subjects_of(entity: TypeSystemEntity) -> Vec<Subject> {
    let of_symbol = |symbol: Option<P<Symbol>>| {
        symbol.map_or_else(Vec::new, |symbol| symbol.declarations().to_vec())
    };
    let (declarations, types) = match entity {
        TypeSystemEntity::Node(node) => (vec![node], Vec::new()),
        TypeSystemEntity::Symbol(symbol) => (of_symbol(Some(symbol)), Vec::new()),
        TypeSystemEntity::Type(t) if t.symbol().is_some() => {
            (of_symbol(t.symbol()), get_types_of_instance(t))
        }
        TypeSystemEntity::Type(t) if t.flags().intersects(TypeFlags::Conditional) => {
            let root = t.as_conditional_type().root();
            (root.and_then(|root| root.node()).into_iter().collect(), get_types_of_instance(t))
        }
        // One of the types that it is made of stands for it.
        TypeSystemEntity::Type(t) => {
            let symbol = get_symbols_in(vec![t]).into_iter().find(|s| !s.declarations().is_empty());
            (of_symbol(symbol), vec![t])
        }
        TypeSystemEntity::Signature(s) => (
            s.declaration().into_iter().collect(),
            s.mapper.get().map_or_else(Vec::new, get_types_of_mapper),
        ),
    };
    let made_of = get_symbols_in(types);
    let subject = |declaration| Subject { declaration, made_of: made_of.clone() };
    declarations.into_iter().map(subject).collect()
}

/// The types that the declaration of `t` is instantiated with.
fn get_types_of_instance(t: P<Type>) -> Vec<P<Type>> {
    let mut types = t.alias().map_or_else(Vec::new, |alias| alias.type_arguments().to_vec());
    if t.object_flags_lazy().intersects(ObjectFlags::Reference) {
        types.extend(t.as_type_reference().resolved_type_arguments.get().into_iter().flatten());
    } else if t
        .flags()
        .intersects(TypeFlags::Object | TypeFlags::TypeParameter | TypeFlags::Conditional)
        && let Some(mapper) = t.mapper()
    {
        types.append(&mut get_types_of_mapper(mapper));
    }
    types
}

/// Something generic whose instances are kept by their type arguments.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Generic {
    Alias(P<Symbol>),
    Conditional(P<ConditionalRoot>),
}

/// An instance that is kept under a key, and the mapper that it is made with.
type Instance = (Generic, CacheHashKey, P<TypeMapper>);

/// An answer that is kept for good and is being computed since `serial`.
pub struct OpenAnswer {
    serial: u32,
    /// Which instance it is, if it is one.
    instance: Option<Instance>,
}

impl Generic {
    fn get_declaration(self) -> Option<P<Node>> {
        match self {
            Self::Alias(symbol) => symbol
                .declarations()
                .iter()
                .copied()
                .find(|&declaration| is_type_alias(declaration)),
            Self::Conditional(root) => root.node(),
        }
    }
}

fn is_constraint(resolution: &TypeResolution) -> bool {
    resolution.property_name == TypeSystemPropertyName::ResolvedBaseConstraint
}

fn can_be_seen_only_as_a_whole(node: P<Node>) -> bool {
    ast::is_call_like_expression(node) || ast::is_function_like(Some(node))
}

impl LeftOut {
    pub fn new(program: &dyn Program) -> Self {
        let is_canonical = !tsrs_core::compat::go_compatible_history();
        let allowed = if !is_canonical {
            LeaveOut::Nothing
        } else if setting() == "outside" {
            LeaveOut::OutsideCircles
        } else {
            LeaveOut::Everywhere
        };
        Self {
            allowed,
            // Not if somebody asks for the signature of a call before its file is checked, as the language server and the
            // linter do: those are the programs whose suggestions are read.
            arguments: is_canonical && program.suggestions_unread() && setting() != "0",
            is_replaceable: false,
            files: ReachedFiles::default(),
            inside: Reached::default(),
            postponed: FxHashMap::default(),
            in_place: Vec::new(),
            replacement: None,
            in_doubt: Vec::new(),
            checked_before: None,
            cross_file_diagnostics: 0,
            is_canonical,
        }
    }

    #[inline]
    pub(crate) fn is_canonical(&self) -> bool {
        self.is_canonical
    }

    fn has_any(&self) -> bool {
        !self.files.is_empty()
    }

    fn get_less(&self) -> LeaveOut {
        match self.allowed {
            LeaveOut::Everywhere => LeaveOut::OutsideCircles,
            _ => LeaveOut::Nothing,
        }
    }

    /// Asks for a replacement that leaves out less, so after two replacements a checker is as in Go.
    fn replace(&mut self, why: &str, file: P<SourceFile>) {
        self.replace_with(self.get_less(), why, file);
    }

    fn replace_with(&mut self, allowed: LeaveOut, why: &str, file: P<SourceFile>) {
        if !self.is_replaceable {
            return;
        }
        if self.replacement.is_none() && setting() == "log" {
            eprintln!("tsrs: a checker is replaced: {why} in {}", file.file_name());
        }
        self.replacement = Some(self.replacement.map_or(allowed, |other| other.min(allowed)));
    }
}

impl Checker {
    /// Runs `f`, which computes the type of a declaration: calls whose type does not depend on their arguments are not
    /// checked in it, but with their file.
    #[inline]
    pub(crate) fn for_type_only<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let around = std::mem::replace(&mut self.type_only, self.left_out.arguments);
        let result = f(self);
        self.type_only = around;
        result
    }

    /// Whether `node` in `file` has to be evaluated now, as in Go:
    /// - it can lead back to its own statement;
    /// - `file` is the file that is being checked, or in an import circle with it (each can refer to what the other
    ///   declares) and `node` can lead back to it;
    /// - `file` is checked later, or `node` leads to such a file: what is found there can depend on what was asked before;
    /// - a message is being made: an error that is found meanwhile is not printed (`MAX_SERIALIZATION_LEVEL`).
    pub(crate) fn must_be_evaluated(&self, file: P<SourceFile>, node: P<Node>) -> bool {
        self.must_be_computed_here(file, node)
            || self
                .program
                .statement_graph_of(file)
                .is_none_or(|graph| graph.is_circular(file, node))
    }

    /// The same for a declaration whose type another checker has published. That is not in a circle of declarations: a
    /// checker that finds one publishes nothing more.
    pub(crate) fn must_be_computed_here(&self, file: P<SourceFile>, node: P<Node>) -> bool {
        if self.left_out.allowed == LeaveOut::Nothing
            || !self.left_out.is_replaceable
            || self.serialization_level > 0
        {
            return true;
        }
        let Some(checking) = self.checking_file.filter(|&checking| checking != file) else {
            return true;
        };
        if self.is_in_circle_with(file, checking) {
            self.left_out.allowed != LeaveOut::Everywhere
                || self
                    .program
                    .statement_graph()
                    .is_none_or(|graph| graph.can_lead_to(file, node, checking))
        } else {
            self.is_checked_before(checking, file)
        }
    }

    fn is_in_circle_with(&self, file: P<SourceFile>, other: P<SourceFile>) -> bool {
        self.program.import_circle(file) == self.program.import_circle(other)
    }

    /// Notes that the types of the declarations that are being resolved since `start` depend on each other. Which type each
    /// of them gets depends on the one that is asked for first, and something that was left out would perhaps have asked for
    /// another one. If there is only one, as in `type Json = { value: Json["value"][] }`, that makes no difference, unless it
    /// is resolved again for the argument of a call in it (`resolution_start`): of `const a = [f(a)]` the first one who asks
    /// gets the type of the array, and the others `any`. Nor does it for types whose constraints lead to each other: none of
    /// them has one. But that needs a single circle. If a constraint leads to it in two ways, see `note_circular_constraint`.
    #[cold]
    pub(crate) fn note_circle(&mut self, start: usize) {
        let (before, circle) = self.type_resolutions.split_at(start);
        let is_resolved_again =
            || before.iter().any(|r| circle.iter().any(|c| c.target == r.target));
        if !self.left_out.is_canonical
            || (circle.len() == 1 || circle.iter().all(|r| is_constraint(r) && r.result))
                && !self.has_begun_another_since(circle[0].serial)
                && !is_resolved_again()
        {
            return;
        }
        self.note_resolutions(start);
    }

    /// Notes that something reads that the constraint of a type leads back to it. In `A extends B | C, B extends A,
    /// C extends B` that happens for `C` if `A` is asked for first: `A` and `B` are found to be circular, and `C` is not.
    /// If `C` is asked for first, all of them are.
    #[inline]
    pub(crate) fn note_circular_constraint(&mut self) {
        if !self.left_out.is_canonical {
            return;
        }
        let open = &self.type_resolutions[self.resolution_start..];
        if let Some(circular) = open.iter().position(|r| is_constraint(r) && !r.result)
            && open[circular..].iter().any(|r| is_constraint(r) && r.result)
        {
            self.note_resolutions(self.resolution_start + circular);
        }
    }

    /// `note_first_question` for everything that is being resolved since `start`.
    #[cold]
    #[inline(never)]
    fn note_resolutions(&mut self, start: usize) {
        let circle = &self.type_resolutions[start..];
        let mut subjects: Vec<_> = circle.iter().flat_map(|r| get_subjects_of(r.target)).collect();
        if subjects.is_empty() {
            subjects.extend(self.current_node.map(Subject::from));
        }
        for subject in subjects {
            self.note_first_question(subject, "a circular declaration");
        }
    }

    /// Whether another answer than a type resolution, which can be asked for from elsewhere too, has begun to be computed
    /// since `serial`, and is not done yet.
    fn has_begun_another_since(&self, serial: u32) -> bool {
        self.kept_answer_since > serial || self.has_begun_another_kind_since(serial)
    }

    /// The same for the other kinds than those of `open_answers`.
    fn has_begun_another_kind_since(&self, serial: u32) -> bool {
        let track = &self.shared_track;
        [
            self.flow_loop_stack.last().map(|l| l.serial),
            self.members_in_progress_since.last().map(|open| open.0),
            self.tested_intersections.last().map(|open| open.1),
            track.open_member_tables.last().map(|open| open.1),
            track.open_declared_members.last().map(|open| open.1),
            track.open_enums.last().map(|open| open.1),
            self.simplifying_indexed_accesses.last().map(|open| open.1),
            self.flow_memo.open_discriminants.last().map(|open| open.1),
        ]
        .into_iter()
        .flatten()
        .any(|since| since > serial)
    }

    /// Notes that what is found for `subject` depends on what is asked for first. If something that was left out would
    /// perhaps have asked for something else, another checker has to find it. A file that Go checks before the current one
    /// must not see the answer at all, and no other checker.
    fn note_first_question(&mut self, subject: impl Into<Subject>, why: &str) {
        let subject = subject.into();
        self.publish_nothing_more();
        if let Some(file) = ast::get_source_file_of_node(subject.declaration)
            && let Some(less) = self.get_replacement_that_asks_for(file, subject.declaration)
            && subject.made_of.iter().all(|&symbol| self.is_known_to_left_out(symbol))
        {
            self.left_out.in_doubt.push(file);
            self.left_out.replace_with(less, why, file);
        }
        self.note_for_files_before(&subject);
    }

    /// Notes that the file of `subject` must not see what is found for it, if Go checks that file before the current one.
    fn note_for_files_before(&mut self, subject: &Subject) {
        if let Some(file) = ast::get_source_file_of_node(subject.declaration)
            && self.checking_file.is_some_and(|checking| self.is_checked_before(file, checking))
            && !subject.made_of.iter().any(|&symbol| self.is_unseen_by(file, symbol))
        {
            let links = self.source_file_links.get(file);
            links.must_be_first.set(true);
            links.first_asked_for.borrow_mut().insert(subject.declaration);
        }
    }

    /// If something that was left out leads to `declaration` in `file`: what a checker may still leave out that evaluates
    /// it. In the current file nothing is left out, and what a later file asks for there comes later.
    fn get_replacement_that_asks_for(
        &mut self,
        file: P<SourceFile>,
        declaration: P<Node>,
    ) -> Option<LeaveOut> {
        if self.is_reached_inside(file, declaration) {
            Some(self.left_out.get_less())
        } else if self.checking_file != Some(file) && self.left_out.files.has(self.program, file) {
            Some(LeaveOut::Nothing)
        } else {
            None
        }
    }

    fn is_known_to_left_out(&mut self, symbol: P<Symbol>) -> bool {
        let declarations = symbol.declarations();
        declarations.is_empty()
            || declarations.iter().any(|&declaration| {
                ast::get_source_file_of_node(declaration).is_none_or(|file| {
                    self.get_replacement_that_asks_for(file, declaration).is_some()
                })
            })
    }

    /// Notes that the unfinished type of `reference` at the loop `key` is read, which is being computed since `serial`. It
    /// can be for another answer that is kept for good, like the type of another variable at the loop. That depends on
    /// which one was asked for first, and something that was left out would perhaps have asked for another one. In the file
    /// that is being checked nothing that leads to a loop is left out.
    #[inline]
    pub(crate) fn note_unfinished_loop(
        &mut self,
        reference: P<Node>,
        key: FlowLoopKey,
        serial: u32,
    ) {
        if self.left_out.is_canonical
            && (self.kept_answer_since >= serial
                || self.type_resolutions.last().is_some_and(|r| r.serial >= serial)
                || self.flow_loop_stack.iter().any(|l| l.serial > serial && l.key != key))
        {
            self.note_answers_from_loop(reference, serial);
        }
    }

    /// The same if a walk that has read the type before, on another way to the loop, uses what it made from it again. Since
    /// then it can have begun a loop for its own variable.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_unfinished_loop_again(&mut self, reference: P<Node>, serial: u32) {
        if let Some(key) = self.flow_loop_stack.iter().find(|l| l.serial == serial).map(|l| l.key) {
            self.note_unfinished_loop(reference, key, serial);
        }
    }

    #[cold]
    #[inline(never)]
    fn note_answers_from_loop(&mut self, reference: P<Node>, serial: u32) {
        self.publish_nothing_more();
        let resolutions = self.type_resolutions.partition_point(|r| r.serial < serial);
        let answers = self.get_answers_since(None, resolutions, serial);
        for answer in answers.into_iter().chain(std::iter::once(reference.into())) {
            if ast::get_source_file_of_node(answer.declaration) != self.checking_file {
                self.note_first_question(answer, "a loop");
            }
        }
    }

    /// The serial of something that begins now, for `note_unfinished_since`. That does nothing with Go's history, so there
    /// no serial is taken: to the memos of inference it means that something happened.
    #[inline]
    pub(crate) fn begin_unfinished(&mut self) -> u32 {
        if self.left_out.is_canonical { self.flow_memo.next_serial() } else { 0 }
    }

    /// Notes that an unfinished answer about `node` is read, which is being computed since `serial`. What is being computed
    /// since then and is kept for good is made from it.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_unfinished_since(&mut self, node: Option<P<Node>>, serial: u32, why: &str) {
        self.note_unfinished_subject_since(node.map(Subject::from), serial, why);
    }

    /// The same for an answer about the type `t`.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_unfinished_type_since(&mut self, t: P<Type>, serial: u32, why: &str) {
        let subject = get_subjects_of(t.into()).into_iter().next();
        self.note_unfinished_subject_since(subject, serial, why);
    }

    fn note_unfinished_subject_since(&mut self, subject: Option<Subject>, serial: u32, why: &str) {
        let resolutions = self.type_resolutions.partition_point(|r| r.serial < serial);
        self.note_unfinished_since_resolution(subject, resolutions, serial, why);
    }

    /// `note_unfinished_since` for something that was begun when there were `resolutions` type resolutions.
    #[cold]
    pub(crate) fn note_unfinished_since_resolution(
        &mut self,
        subject: Option<Subject>,
        resolutions: usize,
        serial: u32,
        why: &str,
    ) {
        if !self.left_out.is_canonical {
            return;
        }
        let node = subject.as_ref().map(|subject| subject.declaration);
        let answers = self.get_answers_since(node, resolutions, serial);
        let since = self.after_variances(serial);
        // Another one than a call or a function can be asked for in several ways.
        if !answers.is_empty()
            || !node.is_some_and(can_be_seen_only_as_a_whole)
                && (self.kept_answer_since >= since
                    || self.flow_loop_stack.iter().any(|l| l.serial > since))
        {
            let subject = subject.or_else(|| self.current_node.map(Subject::from));
            for answer in answers.into_iter().chain(subject) {
                self.note_first_question(answer, why);
            }
        }
    }

    /// When the last type began whose variances are being measured, or `serial` if that was before it. What needs only them
    /// does not count as made from something unfinished: they depend on when they are measured anyway.
    fn after_variances(&self, serial: u32) -> u32 {
        self.variance_stack.last().map_or(serial, |entry| entry.serial.max(serial))
    }

    /// Whether `t` is made of one of the types that variances are measured with.
    pub(crate) fn is_made_for_variances(&self, t: P<Type>) -> bool {
        let markers = [self.marker_super_type, self.marker_sub_type, self.marker_other_type];
        !self.variance_stack.is_empty()
            && get_types_in(get_types_of_instance(t)).iter().any(|part| markers.contains(part))
    }

    /// Notes that an argument of `call` is given `any` as its contextual type, because `call` is being resolved. (If only
    /// its type is asked for, it is resolved again, for which it does not matter who asked first.)
    #[cold]
    #[inline(never)]
    pub(crate) fn note_unfinished_call(&mut self, call: P<Node>) {
        let calls = &self.shared_track.resolving_calls;
        let resolving = std::iter::successors(Some(call), |node| node.parent())
            .find_map(|node| calls.iter().rfind(|&&(resolving, _)| resolving == node));
        if let Some(&(resolving, since)) = resolving {
            self.note_unfinished_since(Some(resolving), since, "a call");
        }
    }

    /// Notes that it is asked whether the switch statement `node` is exhaustive while that is being found out. It is not,
    /// for good. That depends on what was asked for first in the function around it. While the return type of that function is
    /// being inferred it is always the same, whoever asks for the return type.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_unfinished_switch(&mut self, node: P<Node>) {
        if !self.left_out.is_canonical {
            return;
        }
        let around = ast::get_containing_function(node).filter(|&around| {
            let resolutions = self.type_resolutions.iter();
            resolutions.flat_map(|r| get_subjects_of(r.target)).any(|s| s.declaration == around)
        });
        let since = self.shared_track.open_switches.iter().rfind(|open| open.0 == node);
        let since = since.map_or(0, |open| open.1);
        let resolutions = self.type_resolutions.partition_point(|r| r.serial < since);
        if around.is_none() || !self.get_answers_since(around, resolutions, since).is_empty() {
            self.note_first_question(node, "a switch statement");
        } else {
            self.note_for_files_before(&node.into());
        }
    }

    /// Notes that `symbol`, a namespace whose members nobody has asked for yet, is taken for one with members. One without
    /// any is `{}` for those who come later.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_unresolved_namespace(&mut self, symbol: P<Symbol>) {
        let is_value = |export: &P<Symbol>| {
            export.flags().intersects(SymbolFlags::Value)
                && !export.flags().intersects(SymbolFlags::Alias | SymbolFlags::ExportStar)
        };
        if self.left_out.is_canonical
            && !symbol.exports().is_some_and(|exports| exports.values().iter().any(is_value))
            && let Some(&node) = symbol.declarations().first()
        {
            self.note_first_question(node, "an empty namespace");
        }
    }

    /// Notes that `t`, an instantiated type without members that nobody has asked for yet, is taken for one with members.
    /// It is `{}` for those who come later.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_unresolved_empty_type(&mut self, t: P<Type>) {
        if self.left_out.is_canonical
            && let Some(subject) = get_subjects_of(t.into()).into_iter().next()
        {
            self.note_first_question(subject, "an empty type");
        }
    }

    /// Notes that `t` is taken for a type without a constraint, for good, because so many others have led to it.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_kept_at_limit(&mut self, t: P<Type>) {
        if !self.left_out.is_canonical {
            return;
        }
        let subject = get_subjects_of(t.into()).into_iter().next();
        if let Some(subject) = subject.or_else(|| self.current_node.map(Subject::from)) {
            self.note_first_question(subject, "a limit");
        }
    }

    /// Notes that the intersection `t` is looked at while it is tested for never. It is taken for one that is not.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_read_while_tested(&mut self, t: P<Type>) {
        if self.left_out.is_canonical
            && let Some(&(_, serial)) =
                self.tested_intersections.iter().find(|&&(open, _)| open == t)
        {
            let resolutions = self.type_resolutions.partition_point(|r| r.serial < serial);
            let answers = self.get_answers_since(None, resolutions, serial);
            self.read_while_tested.extend(answers.into_iter().map(|answer| (t, answer)));
        }
    }

    /// Notes that the test of the intersection `t` for never is done: what was made from it meanwhile is wrong if it is.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_tested(&mut self, t: P<Type>) {
        let is_never = t.object_flags_lazy().intersects(ObjectFlags::IsNeverIntersection);
        let (of_this, others) = std::mem::take(&mut self.read_while_tested)
            .into_iter()
            .partition(|(tested, _)| *tested == t);
        self.read_while_tested = others;
        let of_this: Vec<_> = of_this;
        for (_, answer) in of_this.into_iter().filter(|_| is_never) {
            self.note_first_question(answer, "an intersection");
        }
    }

    /// The declarations whose types, or members, have begun to be computed after `node`, unless they are inside of a call or
    /// function `node`, so that nobody can ask for them before it.
    pub(crate) fn get_answers_since(
        &self,
        node: Option<P<Node>>,
        resolutions: usize,
        serial: u32,
    ) -> Vec<Subject> {
        let serial = self.after_variances(serial);
        let mut answers: Vec<Subject> = Vec::new();
        for resolution in self.type_resolutions[resolutions..].iter().filter(|r| r.serial >= serial)
        {
            answers.append(&mut get_subjects_of(resolution.target));
        }
        let track = &self.shared_track;
        for &(symbol, _) in track.open_member_tables.iter().filter(|&&(_, since)| since > serial) {
            answers.append(&mut get_subjects_of(symbol.into()));
        }
        let declared = track.open_declared_members.iter().copied();
        let members = self.members_in_progress.iter().copied();
        for (t, _) in
            std::iter::zip(members, self.members_in_progress_since.iter().map(|open| open.0))
                .chain(declared)
                .filter(|&(_, since)| since > serial)
        {
            answers.append(&mut get_subjects_of(t.into()));
        }
        answers.extend(track.open_enums.iter().filter(|e| e.1 > serial).map(|e| e.0.into()));
        if let Some(whole) = node.filter(|&node| can_be_seen_only_as_a_whole(node)) {
            answers.retain(|answer| !ast::is_node_descendant_of(answer.declaration, whole));
        }
        answers
    }

    /// Notes that an answer that is kept for good is made from an unfinished one about `subject`.
    #[cold]
    pub(crate) fn note_unfinished(&mut self, subject: impl Into<Subject>) {
        if self.left_out.is_canonical {
            self.note_first_question(subject, "an answer that depends on an unfinished one");
        }
    }

    /// Runs `f`, which computes something that is kept for good.
    #[inline]
    pub(crate) fn for_kept_answer<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let around = self.begin_answer(None, true);
        let result = f(self);
        self.end_answer(around);
        result
    }

    /// The same for something that can only be made from an unfinished answer while the members of a type are being resolved.
    #[inline]
    pub(crate) fn for_answer_from_members<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let around =
            if self.has_members_in_progress() { self.begin_answer(None, true) } else { None };
        let result = f(self);
        self.end_answer(around);
        result
    }

    /// The same for the instance of `generic` that is made with `mapper` and kept under `key`.
    #[inline]
    pub(crate) fn for_instance<T>(
        &mut self,
        generic: Generic,
        key: CacheHashKey,
        mapper: P<TypeMapper>,
        f: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let counts = self.has_members_in_progress();
        let around = self.begin_answer(Some((generic, key, mapper)), counts);
        let result = f(self);
        self.end_answer(around);
        result
    }

    /// Notes that an answer begins to be computed. What is read unfinished until `end_answer` counts for it if `counts`.
    /// Returns what `end_answer` takes. With Go's history nobody has to know.
    #[inline]
    fn begin_answer(&mut self, instance: Option<Instance>, counts: bool) -> Option<u32> {
        if !self.left_out.is_canonical {
            return None;
        }
        let serial = self.flow_memo.next_serial();
        self.open_answers.push(OpenAnswer { serial, instance });
        let around = self.kept_answer_since;
        if counts {
            self.kept_answer_since = serial;
        }
        Some(around)
    }

    #[inline]
    fn end_answer(&mut self, around: Option<u32>) {
        if let Some(around) = around {
            self.open_answers.pop();
            self.kept_answer_since = around;
        }
    }

    /// Whether it does not matter that the members of `t` are read while they are being resolved, since `serial`, because
    /// only one question can have led to them. That is so if `t` is declared in something generic, whose instance is being
    /// made since before (nobody else knows `t` yet), and if only the same instances have begun since that are being made
    /// already: the outer ones replace what they get now. Types of the paths into another type are like that:
    /// `type Paths<T> = { [K in keyof T]: K | Paths<T[K]> }[keyof T]` leads from `Paths<any>` to itself.
    pub(crate) fn is_known_only_to_its_instance(&mut self, t: P<Type>, serial: u32) -> bool {
        if self.has_begun_another_kind_since(serial)
            || self.type_resolutions.last().is_some_and(|r| r.serial >= serial)
        {
            return false;
        }
        let begun = self.open_answers.partition_point(|open| open.serial < serial);
        let first = (0..begun).find(|&i| {
            let instance = self.open_answers[i].instance;
            instance.is_some_and(|(generic, _, mapper)| self.is_made_by(t, generic, mapper))
        });
        first.is_some_and(|first| {
            let (before, since) = self.open_answers.split_at(begun);
            let is_open = |(generic, key, _): Instance| {
                before[first..]
                    .iter()
                    .filter_map(|open| open.instance)
                    .any(|i| i.0 == generic && i.1 == key)
            };
            since.iter().all(|open| open.instance.is_some_and(is_open))
        })
    }

    /// Whether `t` is declared in `generic` and is an instance with the type arguments of `mapper`.
    fn is_made_by(&mut self, t: P<Type>, generic: Generic, mapper: P<TypeMapper>) -> bool {
        let declaration = t.symbol().and_then(|symbol| symbol.declarations().first().copied());
        let is_inside = |generic| ast::is_node_descendant_of(declaration, generic);
        generic.get_declaration().is_some_and(is_inside)
            && t.mapper().is_some_and(|own| match mapper.data() {
                TypeMapperData::Simple { source, target } => own.map(self, source) == target,
                TypeMapperData::Array { sources, targets } => std::iter::zip(sources, targets)
                    .all(|(&source, &target)| own.map(self, source) == target),
                _ => false,
            })
    }

    /// Notes that `error` is found. It is not printed if that is while the message about another one is made
    /// (`MAX_SERIALIZATION_LEVEL`), and not found again. Something that was left out would perhaps have found it before.
    #[cold]
    pub(crate) fn note_error(&mut self, error: P<Diagnostic>, is_printed: bool) {
        let Some(file) = error.file().filter(|_| self.left_out.is_canonical) else {
            return;
        };
        if is_reported_where_first_asked(error) {
            if self.checking_file.is_some_and(|checking| self.is_checked_before(file, checking)) {
                self.source_file_links.get(file).must_be_first.set(true);
            } else if self.left_out.has_any() {
                let why = "an error at the first question";
                self.left_out.replace_with(LeaveOut::Nothing, why, file);
            }
        } else if !is_printed {
            if self.checking_file.is_some_and(|checking| checking != file) {
                self.source_file_links.get(file).must_be_first.set(true);
            } else if self.left_out.has_any() {
                self.left_out.replace("an error that is not printed", file);
            }
        }
    }

    /// With `TSRS_TYPE_ONLY=again`: something in `file` was left out.
    pub(crate) fn note_left_out(&mut self, file: P<SourceFile>) {
        if setting() == "again" {
            self.left_out.replace("something was left out", file);
        }
    }

    /// Whether something that was left out for a file of its import circle leads to the statement of `node` in `file`.
    fn is_reached_inside(&mut self, file: P<SourceFile>, node: P<Node>) -> bool {
        !self.left_out.inside.is_empty()
            && self.program.statement_graph().is_some_and(|graph| {
                let statement = graph.get_node(file, node);
                statement.is_some_and(|n| self.left_out.inside.has(graph, n))
                    // Nothing in the graph leads to what an `import` declares.
                    || graph.has_file(file) && ast::find_ancestor(node.parent(), ast::is_import_declaration).is_some()
            })
    }

    /// Whether another checker has to check the current file again, and all that this one would check later, because
    /// something that this one has left out can have made a difference. This one can have cached types that Go would not
    /// have found, so it does not check anything again itself.
    pub fn must_be_replaced(&self) -> bool {
        self.left_out.replacement.is_some()
    }

    /// Whether the pass that begins now can replace the checker.
    pub fn set_replaceable(&mut self, is_replaceable: bool) {
        self.left_out.is_replaceable = is_replaceable;
    }

    /// If `must_be_replaced`: the files where this checker has found something that is perhaps not what Go finds. It can
    /// still be asked about a file that does not refer to one of them.
    pub fn files_in_doubt(&self) -> &[P<SourceFile>] {
        &self.left_out.in_doubt
    }

    /// Makes this checker the replacement of `other`, which has finished `files` and will not check another one.
    pub fn take_over_from(&mut self, other: &mut Self, files: impl Iterator<Item = P<SourceFile>>) {
        self.take_finished_files_from(other, files);
        self.left_out.is_replaceable = std::mem::take(&mut other.left_out.is_replaceable);
        self.left_out.checked_before = other.left_out.checked_before.take();
        if let Some(allowed) = other.left_out.replacement.take() {
            self.left_out.allowed = allowed;
            other.drop_cross_file_diagnostics_after(other.left_out.cross_file_diagnostics);
        }
    }

    /// Before the check of `file` or of a part of it. Returns whether this checker can do it, or must be replaced.
    pub(crate) fn begin_file_after_left_out(&mut self, file: P<SourceFile>) -> bool {
        // Without it an async function has an error that is reported when its return type is asked for, and only then if it
        // has no `return`: perhaps by an argument in another file.
        if self.left_out.allowed != LeaveOut::Nothing
            && self.get_global_promise_constructor_symbol_or_nil().is_none()
        {
            self.left_out.allowed = LeaveOut::Nothing;
        }
        self.left_out.cross_file_diagnostics = self.cross_file_diagnostic_count();
        let links = self.source_file_links.get(file);
        if links.must_be_first.get() && self.left_out.is_replaceable {
            let graph = self.program.statement_graph();
            let asked_for = links.first_asked_for.borrow();
            let before = graph.map(|g| g.get_files_asking_first(file, asked_for.iter().copied()));
            self.left_out.checked_before = before.map(|before| (file, before));
            self.left_out.replace("a question from a file that is checked before", file);
        }
        !self.must_be_replaced()
    }

    /// Before the check of `file` by a checker that has taken it over: checks the files that tsgo checks before it and that
    /// ask first for what the other checker was in doubt about, as far as they can refer to `file`. In a circle of
    /// declarations it makes a difference where it is entered.
    pub(crate) fn check_files_before(
        &mut self,
        ctx: &Context,
        file: P<SourceFile>,
        check_unused: bool,
    ) {
        let Some((_, before)) = self.left_out.checked_before.take_if(|(of, _)| *of == file) else {
            return;
        };
        for &other in &before {
            self.check_source_file(ctx, other, check_unused);
        }
        // For the next checker, if this one must be replaced too.
        self.left_out.checked_before = Some((file, before));
        self.ctx = Some(ctx.clone());
    }

    /// The signature of the call `node` if its type is known without a look at the arguments, and nothing in the import
    /// circle that is being checked depends on when they are looked at.
    pub(crate) fn get_signature_without_arguments(
        &mut self,
        node: P<Node>,
        candidates: &[P<Signature>],
        type_arguments: &[P<Node>],
    ) -> Option<P<Signature>> {
        if !(ast::is_call_expression(node) || ast::is_new_expression(node))
            || is_super_call(node)
            || node.arguments().is_empty()
            || ast::is_in_js_file(node)
        {
            return None;
        }
        let file = get_file_unless_in_function_with_loop(node)?;
        if self.must_be_evaluated(file, node) {
            return None;
        }
        let signature = match candidates {
            [single] if single.type_parameters().is_empty() => *single,
            _ if type_arguments.is_empty() => {
                self.get_overload_with_common_return_type(node, candidates)?
            }
            _ => self.get_signature_of_type_arguments(node, candidates, type_arguments)?,
        };
        self.check_later(file, node);
        Some(signature)
    }

    /// The first overload that takes as many arguments as `node` has, if no overload is generic and all return one type.
    fn get_overload_with_common_return_type(
        &mut self,
        node: P<Node>,
        candidates: &[P<Signature>],
    ) -> Option<P<Signature>> {
        if candidates.iter().any(|s| !s.type_parameters().is_empty()) {
            return None;
        }
        let args = self.get_effective_call_arguments(node);
        let &chosen =
            candidates.iter().find(|&&s| self.has_correct_arity(node, &args, s, false))?;
        self.returns_same_type(chosen, candidates).then_some(chosen)
    }

    /// The instantiation of a candidate with the type arguments that `node` is written with, if all candidates that take
    /// as many type arguments and arguments return one type, and so does the signature that a call with an error gets.
    fn get_signature_of_type_arguments(
        &mut self,
        node: P<Node>,
        candidates: &[P<Signature>],
        type_arguments: &[P<Node>],
    ) -> Option<P<Signature>> {
        let args = self.get_effective_call_arguments(node);
        let mut instantiations = Vec::new();
        let mut same_with_error = candidates.len() == 1;
        for &candidate in candidates {
            // The arity of a generic rest parameter is that of its type argument.
            if self.get_non_array_rest_type(candidate).is_some() {
                return None;
            }
            if candidate.type_parameters().is_empty()
                || !Self::has_correct_type_argument_arity(candidate, type_arguments)
                || !self.has_correct_arity(node, &args, candidate, false)
            {
                continue;
            }
            let is_js = ast::is_in_js_file(candidate.declaration());
            let type_parameters = candidate.type_parameters();
            same_with_error &= type_arguments.len() == type_parameters.len();
            let given: Vec<P<Type>> =
                type_arguments.iter().map(|&n| self.get_type_from_type_node(n)).collect();
            let least = Self::get_min_type_argument_count(type_parameters);
            let types =
                self.fill_missing_type_arguments(&given, type_parameters, least, is_js).to_vec();
            instantiations.push(self.get_signature_instantiation(candidate, &types, is_js, &[]));
        }
        let &chosen = instantiations.first()?;
        if !same_with_error {
            // Another candidate, or other types for the missing type arguments.
            let mut candidates = candidates.to_vec();
            let picked = self.pick_longest_candidate_signature(
                node,
                &mut candidates,
                &args,
                CheckMode::Normal,
            );
            if self.get_return_type_of_signature(picked)
                != self.get_return_type_of_signature(chosen)
            {
                return None;
            }
        }
        self.returns_same_type(chosen, &instantiations).then_some(chosen)
    }

    /// Whether it makes no difference to the code around a call which of `signatures` it has.
    fn returns_same_type(&mut self, chosen: P<Signature>, signatures: &[P<Signature>]) -> bool {
        if signatures.len() == 1 {
            return true;
        }
        let return_type = self.get_return_type_of_signature(chosen);
        signatures.iter().all(|&s| {
            self.get_return_type_of_signature(s) == return_type
                && self.get_type_predicate_of_signature(s).is_none()
        })
    }
}

/// The file of `node`, unless `node` is in a function with a loop. The types of the variables that the loop assigns can
/// depend on each other, and on which one is asked for first.
fn get_file_unless_in_function_with_loop(node: P<Node>) -> Option<P<SourceFile>> {
    let mut outer = node;
    while let Some(parent) = outer.parent() {
        if parent.flags().intersects(NodeFlags::HasLoop) {
            return None;
        }
        outer = parent;
    }
    ast::get_source_file_of_node(outer)
}
