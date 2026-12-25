//! tsrs-only: remembers which module an import declaration resolved to.
//!
//! Go resolves the module specifier again for every import specifier of a declaration, twice for most (the alias's
//! target, then `checkAliasSymbol`'s immediate target), and again for the declaration itself: on vscode 81% of the
//! resolutions repeat one already made for the same specifier. Each repeat finds the importing file and the resolution
//! mode, probes the ambient modules and the resolution table and walks the reporting conditions to reach the same symbol.
//!
//! Only a resolution that a repeat would run without any effect is kept (`remember_module`): it had no import
//! attributes, found a module and reported nothing. The table lives while files are checked, when no symbol is merged any
//! more; should one be merged after all, `record_merged_symbol` empties it.

use crate::*;

const SLOTS: usize = 1 << 8;

#[derive(Clone, Copy)]
struct ModuleMemoSlot {
    location: P<Node>,
    specifier: P<Node>,
    module: P<Symbol>,
    /// `get_external_module_member` reads the members from the module symbol itself (`remember_plain_module`).
    plain: bool,
}

#[derive(Default)]
pub struct ModuleMemo {
    /// Direct-mapped by the location; allocated by the first store.
    slots: Vec<Option<ModuleMemoSlot>>,
}

impl ModuleMemo {
    #[inline]
    fn index(location: P<Node>) -> usize {
        ((location.to_bits() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 56) as usize
            & (SLOTS - 1)
    }

    /// The module `specifier` resolved to from `location`.
    #[inline]
    pub(crate) fn module(&self, location: P<Node>, specifier: P<Node>) -> Option<P<Symbol>> {
        let slot = (*self.slots.get(Self::index(location))?)?;
        (slot.location == location && slot.specifier == specifier).then_some(slot.module)
    }

    /// The module whose exports are what `declaration`'s specifiers name, if that is known to be all there is to it.
    #[inline]
    pub(crate) fn plain_module(&self, declaration: P<Node>) -> Option<P<Symbol>> {
        let slot = (*self.slots.get(Self::index(declaration))?)?;
        (slot.location == declaration && slot.plain).then_some(slot.module)
    }

    pub(crate) fn remember_module(
        &mut self,
        location: P<Node>,
        specifier: P<Node>,
        module: P<Symbol>,
    ) {
        if self.slots.is_empty() {
            self.slots.resize(SLOTS, None);
        }
        self.slots[Self::index(location)] =
            Some(ModuleMemoSlot { location, specifier, module, plain: false });
    }

    /// Marks the remembered resolution of `declaration` as plain.
    pub(crate) fn remember_plain_module(&mut self, declaration: P<Node>) {
        if let Some(Some(slot)) = self.slots.get_mut(Self::index(declaration))
            && slot.location == declaration
        {
            slot.plain = true;
        }
    }

    pub(crate) fn clear(&mut self) {
        self.slots.clear();
    }
}
