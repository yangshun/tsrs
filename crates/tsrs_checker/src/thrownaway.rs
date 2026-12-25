//! Errors that tsgo throws away because the file they are in has been checked before (`--fast` with several checkers).
//!
//! Checking a file can cause an error in another one: with `interface A extends Pick<T, "a"> {}`, where `T` maps the
//! members of `A`, the type parameter of `Pick` gets a circular constraint, which is reported in lib.es5.d.ts. A checker
//! of tsgo goes through its files in program order and collects the errors of each right after checking it, so this one
//! comes too late. With `--fast` a checker can check a file before an earlier one (notes/perf-checker-stealing.md) and
//! would print the error.
//!
//! It is left out only if the earlier file cannot cause it too: if it is about an instance made of a type that the
//! earlier file cannot refer to. An error about what the earlier file declares, or about an instance of its own, is found
//! by its own check as well, in tsgo before any other.

use crate::mapper::TypeMapperData;
use crate::*;
use std::fmt::Display;

/// How many types of an instance are looked at. If they are more, the error is printed.
const MAX_TYPES: usize = 64;

impl Checker {
    /// `error` about an instance that `mapper` makes (`None`: about a declaration), unless tsgo throws it away.
    #[cold]
    pub(crate) fn error_of_instance(
        &mut self,
        location: P<Node>,
        mapper: Option<P<TypeMapper>>,
        message: &'static Message,
        args: &[&dyn Display],
    ) -> P<Diagnostic> {
        if self.is_error_of_instance_thrown_away(location, mapper) {
            // Memos must still see that the evaluation reported something.
            self.diagnostic_adds = self.diagnostic_adds.wrapping_add(1);
            return new_diagnostic_for_node(Some(location), Some(message), args);
        }
        self.error(Some(location), message, args)
    }

    fn is_error_of_instance_thrown_away(
        &self,
        location: P<Node>,
        mapper: Option<P<TypeMapper>>,
    ) -> bool {
        if tsrs_core::compat::go_compatible_history() {
            return false;
        }
        let (Some(mapper), Some(checking), Some(file)) =
            (mapper, self.checking_file, ast::get_source_file_of_node(Some(location)))
        else {
            return false;
        };
        let position = |file| self.program.diagnostics_slot(file).map(|(position, _)| position);
        position(file).zip(position(checking)).is_some_and(|(file, checking)| file < checking)
            && self.is_made_of_types_unseen_by(file, mapper)
    }

    fn is_made_of_types_unseen_by(&self, file: P<SourceFile>, mapper: P<TypeMapper>) -> bool {
        let mut types: Vec<P<Type>> = Vec::new();
        let mut mappers = vec![mapper];
        while let Some(mapper) = mappers.pop() {
            match mapper.data() {
                TypeMapperData::Simple { target, .. }
                | TypeMapperData::ArrayToSingle { target, .. } => types.push(target),
                TypeMapperData::Array { targets, .. } => types.extend_from_slice(targets),
                TypeMapperData::Merged { m1, m2 } | TypeMapperData::Composite { m1, m2 } => {
                    mappers.extend([m1, m2]);
                }
                TypeMapperData::Deferred { .. }
                | TypeMapperData::Function { .. }
                | TypeMapperData::Inference { .. } => {}
            }
        }
        let is_unseen = |symbol: P<Symbol>| {
            symbol.declarations().iter().any(|&declaration| {
                ast::get_source_file_of_node(Some(declaration))
                    .is_some_and(|other| self.program.is_before_and_cannot_see(file, other))
            })
        };
        let mut next = 0;
        while next < types.len().min(MAX_TYPES) {
            let t = types[next];
            next += 1;
            let alias = t.alias();
            if t.symbol().is_some_and(is_unseen)
                || alias.and_then(|alias| alias.symbol()).is_some_and(is_unseen)
            {
                return true;
            }
            if let Some(alias) = alias {
                types.extend_from_slice(alias.type_arguments());
            }
            if t.flags().intersects(TypeFlags::UnionOrIntersection) {
                types.extend_from_slice(t.types());
            } else if t.flags().intersects(TypeFlags::Index) {
                types.extend(t.as_index_type().target());
            } else if t.flags().intersects(TypeFlags::IndexedAccess) {
                let access = t.as_indexed_access_type();
                types.extend(access.object_type());
                types.extend(access.index_type.get());
            }
        }
        false
    }
}
