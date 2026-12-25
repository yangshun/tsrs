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
//! While `Checker::type_only` is set, `resolve_call` returns the signature of such a call at once. The checker that checks
//! the file checks the call in full afterwards (`check_postponed`), so every diagnostic is reported, by that checker
//! and once. All checkers follow the same rule, the file's own included: the type of a declaration does not depend on which
//! checker computed it.
//!
//! What can differ from Go: a circular reference that runs only through an argument is not one (TS7022 and the like), and
//! one that runs through other places as well can be entered, and reported, at another declaration. An argument that names
//! the declaration it is part of is recognized (`can_come_back`) and evaluated as in Go; one that comes back through
//! another declaration is not. This is why only the canonical checker history has it.
//!
//! When an argument is checked matters as well. What Go finds for a variable at a loop depends on where it is asked for
//! first, and Go keeps that answer (`flowLoopCache`). In a loop that assigns `saved = state` and `state = saved` the type
//! of `saved` lacks a part if it is computed while that of `state` is. The first `return` of a function makes Go infer the
//! return type, so `return finish(saved, state)` asks before the loop is checked, and has to do so here. Hence a call in a
//! function or a file with a loop is evaluated as in Go (`NodeFlags::HasLoop`). Any other call is checked in full before
//! the next statement of its file, or before the first if the file is not being checked yet: its arguments can ask for the
//! return type of a function that has a loop.

use crate::*;
use std::sync::OnceLock;

/// `TSRS_TYPE_ONLY=0` turns it off, for a comparison.
fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        !tsrs_core::compat::go_compatible_history()
            && std::env::var("TSRS_TYPE_ONLY").as_deref() != Ok("0")
    })
}

/// Whether the checkers of `program` leave out arguments. Only if nobody asks for the signature of a call before its file
/// is checked, as the language server and the linter do: those are the programs whose suggestions are read.
pub fn leaves_out_arguments(program: &dyn Program) -> bool {
    enabled() && program.suggestions_unread()
}

impl Checker {
    /// Runs `f`, which computes the type of a declaration: calls whose type does not depend on their arguments are not
    /// checked in it, but with their file.
    #[inline]
    pub(crate) fn for_type_only<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let around = std::mem::replace(&mut self.type_only, self.leaves_out_arguments);
        let result = f(self);
        self.type_only = around;
        result
    }

    /// Has the checker of its file evaluate `node` in full: a call whose arguments were left out, or a declaration whose type
    /// came from another checker (sharedresults.rs).
    pub(crate) fn check_later(&mut self, node: P<Node>) {
        let file = ast::get_source_file_of_node(node).unwrap();
        if self.checking_file == Some(file) {
            self.postponed.push(node);
            return;
        }
        let links = self.source_file_links.get(file);
        if !links.type_checked.get() {
            links.postponed.borrow_mut().push(node);
        }
    }

    /// Evaluates what `check_later` put off in the file that is being checked. While something is being computed it does
    /// nothing: the next statement asks again.
    #[cold]
    pub(crate) fn check_postponed(&mut self) {
        if self.checks_postponed
            || self.type_only
            || self.type_resolutions.len() != self.abandoned_type_resolutions
            || !self.flow_loop_stack.is_empty()
            || !self.contextual_infos.is_empty()
            || !self.inference_context_infos.is_empty()
        {
            return;
        }
        self.checks_postponed = true;
        let save_current_node = self.current_node;
        let save_within_unreachable_code = std::mem::take(&mut self.within_unreachable_code);
        while !self.postponed.is_empty() {
            // The order in which they were put off depends on the files that were checked before.
            let mut nodes = std::mem::take(&mut self.postponed);
            nodes.sort_by_key(|node| (node.pos().order_key(), node.end().order_key()));
            nodes.dedup();
            for node in nodes {
                self.current_node = Some(node);
                self.instantiation_count = 0;
                match node.kind() {
                    Kind::CallExpression | Kind::NewExpression => {
                        self.signature_links.get(node).resolved_signature.set(None);
                        self.check_expression(node);
                    }
                    Kind::VariableDeclaration => {
                        self.check_declaration_initializer(node, CheckMode::Normal, None);
                    }
                    _ => {
                        self.get_return_type_from_body(node, CheckMode::Normal);
                    }
                }
            }
        }
        self.within_unreachable_code = save_within_unreachable_code;
        self.current_node = save_current_node;
        self.checks_postponed = false;
    }

    /// The signature of the call `node` if its type is known without a look at the arguments. They are then checked with
    /// the file of `node`.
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
        let signature = match candidates {
            [single] if single.type_parameters().is_empty() => *single,
            _ if type_arguments.is_empty() => {
                self.get_overload_with_common_return_type(node, candidates)?
            }
            _ => self.get_signature_of_type_arguments(node, candidates, type_arguments)?,
        };
        if can_come_back(node) {
            return None;
        }
        self.check_later(node);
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

/// Whether checking an argument of the call `node` can ask for the type of a declaration that the call is part of and
/// whose type comes from its initializer or its body: the type is circular then. The argument names the declaration (the
/// search is one of the text, so it finds a few names too many), or a variable that a loop around the call assigns, as in
/// `while (x) { const next = f(x); x = next; }`. A function with a loop anywhere counts: when its variables are asked for
/// matters too.
///
/// Also whether the call is one of the declaration itself, which is circular whatever the arguments are. Go can miss that
/// because of them: in `function f(x: any) { switch (f(0)) { case 1: die() } switch (f(x)) { case 1: return 1 } }` the type
/// of `x` depends on whether the first `switch` ends, and with that question answered nothing comes back to `f`.
fn can_come_back(node: P<Node>) -> bool {
    let Some(text) = get_searched_text(node) else {
        return true;
    };
    if text.contains("\\u") {
        return true; // A name can be written with escapes.
    }
    let mut inner = node;
    while let Some(outer) = inner.parent() {
        if outer.flags().intersects(NodeFlags::HasLoop) {
            return true;
        }
        let names = match outer.kind() {
            Kind::SourceFile => return false,
            Kind::VariableDeclaration
            | Kind::Parameter
            | Kind::FunctionDeclaration
            | Kind::FunctionExpression
            | Kind::ArrowFunction => {
                outer.type_node().is_none() && names_binding(text, outer.name(), outer)
            }
            Kind::MethodDeclaration
            | Kind::GetAccessor
            | Kind::PropertyDeclaration
            | Kind::PropertyAssignment => outer.type_node().is_none() && names_member(text, outer),
            Kind::BinaryExpression => names_assigned_property(text, outer),
            Kind::ExportAssignment => has_name(text, "default", |_| true),
            Kind::HeritageClause => {
                outer.parent().is_some_and(|class| names_binding(text, class.name(), class))
            }
            _ => false,
        };
        if names {
            return true;
        }
        inner = outer;
    }
    false
}

/// The text of the call `node` from the names at the end of its callee on: of `f(1).a.b(x)` it is `a.b(x`. A call in the
/// callee is looked at on its own.
fn get_searched_text(node: P<Node>) -> Option<&'static str> {
    let mut first = node.expression()?;
    while ast::is_property_access_expression(first) {
        let object = first.expression()?;
        if !(ast::is_property_access_expression(object)
            || ast::is_identifier(object)
            || object.kind() == Kind::ThisKeyword)
        {
            first = first.name()?;
            break;
        }
        first = object;
    }
    if !matches!(first.kind(), Kind::Identifier | Kind::PrivateIdentifier | Kind::ThisKeyword) {
        first = node.arguments().first().copied()?;
    }
    let start = first.pos().source_offset()? as usize;
    let end = node.arguments().last()?.end().source_offset()? as usize;
    ast::get_source_file_of_node(node)?.text().get(start..end)
}

/// Whether `text` has one of the names that `name`, an identifier or a binding pattern of `declaration`, declares, other
/// than as the name of a property (`x.name`), or a name that an import of the same file gives it.
fn names_binding(text: &str, name: Option<P<Node>>, declaration: P<Node>) -> bool {
    let Some(name) = name else {
        return false;
    };
    if ast::is_binding_pattern(name) {
        let elements = name.elements();
        return elements.iter().any(|element| names_binding(text, element.name(), declaration));
    }
    ast::is_identifier(name)
        && (has_name(text, name.text(), |before| {
            get_object_before(before).is_none_or(|object| is_namespace(object, declaration))
        }) || is_imported_as_name_in(text, name.text(), declaration))
}

/// The last name of `x` if `before` ends with `x.`, the start of a property access.
fn get_object_before(before: &str) -> Option<&str> {
    let object = before.trim_end().strip_suffix('.')?;
    if object.ends_with("..") {
        return None; // a spread
    }
    let object = object.trim_end_matches(|c: char| c.is_whitespace() || "?!)".contains(c));
    object.rsplit(|c| !is_name_part(c)).next()
}

/// Whether the declarations around `node` can be properties of `object`: a namespace that `node` is in, or an imported
/// module, which can be its own.
fn is_namespace(object: &str, node: P<Node>) -> bool {
    let mut outer = node.parent();
    while let Some(n) = outer {
        if ast::is_module_declaration(n) && n.name().is_some_and(|name| name.text() == object) {
            return true;
        }
        outer = n.parent();
    }
    object == "globalThis"
        || imports_of(node).any(|bindings| {
            ast::is_namespace_import(bindings)
                && bindings.name().is_some_and(|name| name.text() == object)
        })
}

/// Whether `text` has the name that `name` gets by an import `{ name as other }` in the file of `node`.
fn is_imported_as_name_in(text: &str, name: &str, node: P<Node>) -> bool {
    imports_of(node).filter(|&bindings| ast::is_named_imports(bindings)).any(|bindings| {
        bindings.elements().iter().any(|specifier| {
            specifier.property_name().is_some_and(|imported| imported.text() == name)
                && specifier.name().is_some_and(|local| has_name(text, local.text(), |_| true))
        })
    })
}

/// The named bindings of the import declarations in the file of `node`.
fn imports_of(node: P<Node>) -> impl Iterator<Item = P<Node>> {
    let file = ast::get_source_file_of_node(node);
    file.map_or(&[][..], |file| file.imports()).iter().filter_map(|specifier| {
        let import = specifier.parent().filter(|&n| ast::is_import_declaration(n))?;
        import.import_clause()?.as_import_clause().named_bindings
    })
}

/// Whether `text` can read the type of `member`: it has its name, or an object that can have it as a value.
fn names_member(text: &str, member: P<Node>) -> bool {
    let Some(name) = member.name() else {
        return false;
    };
    // `this.name` is looked at by its name.
    let has_this = has_name_followed_by(text, "this", |after| {
        let after = after.trim_start();
        let after = after.strip_prefix('!').unwrap_or(after);
        !(after.starts_with('.') || after.starts_with("?."))
    });
    let is_named = match name.kind() {
        Kind::Identifier | Kind::PrivateIdentifier | Kind::StringLiteral => {
            has_name(text, name.text(), |_| true)
        }
        _ => has_name(text, "this", |_| true),
    };
    match member.parent().filter(|&n| ast::is_class_like(n)) {
        Some(class) => {
            has_this
                || is_named
                || class.name().is_some_and(|class| has_name(text, class.text(), |_| true))
        }
        // The variable that has the object literal as its value is found on its own.
        None => has_this || is_named && has_name(text, "this", |_| true),
    }
}

/// Whether `node` is `x.name = ...` and `text` has the name.
fn names_assigned_property(text: &str, node: P<Node>) -> bool {
    ast::is_assignment_expression(node, true)
        && Some(node.as_binary_expression().left()).is_some_and(|left| {
            ast::is_property_access_expression(left)
                && left.name().is_some_and(|name| has_name(text, name.text(), |_| true))
        })
}

fn is_name_part(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// Whether `name` is in `text` as a whole word after a text that `accepts`.
fn has_name(text: &str, name: &str, accepts: impl Fn(&str) -> bool) -> bool {
    names_in(text, name).any(|(before, _)| accepts(before))
}

/// Whether `name` is in `text` as a whole word before a text that `accepts`.
fn has_name_followed_by(text: &str, name: &str, accepts: impl Fn(&str) -> bool) -> bool {
    names_in(text, name).any(|(_, after)| accepts(after))
}

/// The text before and after each place where `name` is in `text` as a whole word.
fn names_in<'a>(text: &'a str, name: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> {
    let places = (!name.is_empty()).then(|| text.match_indices(name)).into_iter().flatten();
    places.map(|(at, found)| (&text[..at], &text[at + found.len()..])).filter(|(before, after)| {
        !before.chars().next_back().is_some_and(is_name_part)
            && !after.chars().next().is_some_and(is_name_part)
    })
}
