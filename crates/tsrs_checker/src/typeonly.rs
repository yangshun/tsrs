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
//! While `Checker::type_only` is set, `resolve_call` returns the signature of such a call at once and puts the call on
//! the list of deferred nodes of its file (`check_arguments_later`). The checker that checks the file finds it there and
//! checks it in full, so every diagnostic is reported, by that checker and once. All checkers follow the same rule, the
//! file's own included: the type of a declaration does not depend on which checker computed it.
//!
//! What can differ from Go: a circular reference that runs only through an argument is not one (TS7022 and the like). The
//! common case, an argument that names the declaration it is part of, is recognized (`names_declaration_around`) and
//! evaluated as in Go; one that comes back through another declaration is not. A call with an error can also get another
//! type if overloads differ in the number of arguments they take. This is why only the canonical checker history has it.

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

    /// Has the checker of its file check the call `node` in full.
    fn check_arguments_later(&mut self, node: P<Node>) {
        let links = self.source_file_links.get(ast::get_source_file_of_node(node).unwrap());
        if !links.type_checked.get() {
            links.deferred_nodes.borrow_mut().insert(node);
            links.unchecked_calls.borrow_mut().insert(node);
        }
    }

    /// Checks the deferred node `node` of `file` in full if it is a call whose arguments were left out. True if that was
    /// all: checking the call did not defer it again.
    pub(crate) fn check_left_out_arguments(&mut self, file: P<SourceFile>, node: P<Node>) -> bool {
        if !self.source_file_links.get(file).unchecked_calls.borrow_mut().remove(&node) {
            return false;
        }
        self.signature_links.get(node).resolved_signature.set(None);
        self.rechecked_call = Some(node);
        self.check_expression(node);
        self.rechecked_call.take().is_some()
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
        if names_declaration_around(node) {
            return None;
        }
        self.check_arguments_later(node);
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
    /// as many type arguments and arguments return one type.
    fn get_signature_of_type_arguments(
        &mut self,
        node: P<Node>,
        candidates: &[P<Signature>],
        type_arguments: &[P<Node>],
    ) -> Option<P<Signature>> {
        let args = self.get_effective_call_arguments(node);
        let mut instantiations = Vec::new();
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
            let given: Vec<P<Type>> =
                type_arguments.iter().map(|&n| self.get_type_from_type_node(n)).collect();
            let least = Self::get_min_type_argument_count(type_parameters);
            let types =
                self.fill_missing_type_arguments(&given, type_parameters, least, is_js).to_vec();
            instantiations.push(self.get_signature_instantiation(candidate, &types, is_js, &[]));
        }
        let &chosen = instantiations.first()?;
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

/// Whether an argument of the call `node` names a declaration that the call is part of and whose type comes from its
/// initializer or its body. Checking the arguments then can find that this type is circular.
fn names_declaration_around(node: P<Node>) -> bool {
    let Some(text) = get_arguments_text(node) else {
        return true;
    };
    if text.contains("\\u") {
        return true; // A name can be written with escapes.
    }
    let mut inner = node;
    while let Some(outer) = inner.parent() {
        let names = match outer.kind() {
            Kind::SourceFile => return false,
            Kind::VariableDeclaration
            | Kind::Parameter
            | Kind::FunctionDeclaration
            | Kind::FunctionExpression
            | Kind::ArrowFunction => {
                outer.type_node().is_none() && names_binding(text, outer.name())
            }
            Kind::MethodDeclaration
            | Kind::GetAccessor
            | Kind::PropertyDeclaration
            | Kind::PropertyAssignment => outer.type_node().is_none() && names_member(text, outer),
            Kind::HeritageClause => {
                outer.parent().is_some_and(|class| names_binding(text, class.name()))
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

fn get_arguments_text(node: P<Node>) -> Option<&'static str> {
    let arguments = node.arguments();
    let start = arguments.first()?.pos().source_offset()? as usize;
    let end = arguments.last()?.end().source_offset()? as usize;
    ast::get_source_file_of_node(node)?.text().get(start..end)
}

/// Whether `text` has one of the names that `name`, an identifier or a binding pattern, declares, other than as the name
/// of a property (`x.name`).
fn names_binding(text: &str, name: Option<P<Node>>) -> bool {
    let Some(name) = name else {
        return false;
    };
    if ast::is_binding_pattern(name) {
        return name.elements().iter().any(|element| names_binding(text, element.name()));
    }
    ast::is_identifier(name)
        && has_name(text, name.text(), |before| !before.ends_with('.') || before.ends_with("..."))
}

/// Whether `text` has `this.name` or `Class.name` for the name of `member`, a member of a class or an object literal.
fn names_member(text: &str, member: P<Node>) -> bool {
    let class_name = member.parent().filter(|&n| ast::is_class_like(n)).and_then(|n| n.name());
    member.name().is_some_and(|name| {
        ast::is_member_name(name)
            && has_name(text, name.text(), |before| {
                let object = before.strip_suffix('.').map(|o| o.strip_suffix('?').unwrap_or(o));
                object.is_some_and(|object| {
                    object.ends_with("this")
                        || class_name.is_some_and(|class| object.ends_with(class.text()))
                })
            })
    })
}

/// Whether `name` is in `text` as a whole word after a text that `accepts`.
fn has_name(text: &str, name: &str, accepts: impl Fn(&str) -> bool) -> bool {
    let is_part = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    !name.is_empty()
        && text.match_indices(name).any(|(at, _)| {
            let (before, after) = (&text[..at], &text[at + name.len()..]);
            !before.chars().next_back().is_some_and(is_part)
                && !after.chars().next().is_some_and(is_part)
                && accepts(before)
        })
}
