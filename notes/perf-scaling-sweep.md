# Program shapes whose cost grows faster than their size (2026-12-25)

About 160 generated shapes of ordinary code, each in two sizes `n` and `2n`: declarations, unions, calls, flow analysis,
JSX, library-like types and `declaration: true`. One checker, default mode, instructions under qemu-user, base 074d60b.
A shape counts if doubling it costs much more than twice as much. tsgo grows the same way on nearly all of them.

## Done

| shape | cause | change |
| --- | --- | --- |
| functions, files and objects with hundreds of statements that read names declared above | every walk asks each declaration whether it is the one it looks for, by symbol | compare the names first (`is_declaration_of_another_name`, notes/flow-memo.md) |
| files with thousands of number literals | the hash of small integers differed only in bits that FxHash loses | fold the upper half into the lower (`impl Hash for Number`) |

## Exact, not done

Figures are instructions for `n` and `2n`.

- **Hundreds of joins (`if`, `?.`, `??`) in one function** (300 and 600 optional chains without guards: 149 and 4,063
  M). A walk searches its list of shared nodes at each of them. An index halves the larger one and gains nothing on
  projects (notes/flow-memo.md).
- **`table[key]` with a key of a union type** (100 and 200 reads of a table with 200 keys: 316 and 1,198 M). The type is
  taken for each constituent of the key's type, and each walks the flow of the same reference. If a walk only passed
  plain steps its way does not depend on the declared type, so one walk could answer for all of them, until
  `forget_answers` or `forget_reachable_flow_nodes` runs.
- **Truthiness tests on a value of a large literal union** (500 and 1,000 functions and members: 200 and 712 M).
  `get_type_facts` looks at each member; for a union of literals the facts follow from flags and literal values.
- **Object literals where a union of n object types is expected** (128 and 387 M). Three facts about the union are
  computed again for each literal, by going through it.
- **`f([{...}, {...}])` with n rows that have different property sets** (300 and 600 rows: 948 and 5,282 M).
  `discriminate_type_by_discriminable_items` tests all pairs; the names a constituent lacks could rule it out at once.
- **n overloads that differ in a string literal** (200 and 400: 68 and 228 M). Every candidate gets a full comparison.
- **Guards on optional chains and on `o["k"]`** (50 and 100: 29 and 117 M). Such references have no key in the flow
  memo. Giving them one was tried and gave wrong types (notes/flow-memo.md).
- **Class hierarchies more than 100 levels deep** (75 and 150: 64 and 366 M, cubic). Each level looks up each member in
  all levels above.
- **`declaration: true`** in workspaces with many packages, for types from modules that a file does not import (50 and
  100 packages: 1,462 and 5,809 M; 100 and 200 `paths` entries: 1,596 and 5,917 M): module specifiers are worked out
  again for every file, symbol and `paths` entry.

## Not exact

- **Rows with different property sets in a JSON file or an array** (250 and 500 rows: 550 and 2,086 M). Subtype
  reduction compares all pairs. Skipping a pair because one row lacks a property of the other gave other output for
  JavaScript object literals and for names of the global `Object` type.
- **`{ [K in E["kind"]]: (e: Extract<E, { kind: K }>) => R }`** (150 and 300 kinds: 148 and 560 M). Each of the n × n
  conditional types counts as an instantiation (TS2589) and leaves entries that count for TS2859.
- **Chains that take one member after another from a union**: each step makes a union type with an id, as in tsgo.
