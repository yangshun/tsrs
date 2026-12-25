# perf-reduced-intersections: properties that `getReducedType` makes and nobody reads (2026-12-25)

`getReducedType` of an intersection asks `somePropertyReducesToNever`, which creates the combined property of every
name that two constituents share, only to test whether it is a discriminant of type `never`. Base: 53c59aa.

## What was counted (single-threaded, temporary counters)

| | mui-docs | supabase-studio | t3code-server | webpack |
| --- | ---: | ---: | ---: | ---: |
| intersections tested | 33,140 | 28,165 | 31,919 | 7,582 |
| combined properties created for the test | 434,621 | 20,753 | 28,890 | 13,867 |
| lookups that found a combined property in a cache afterwards | 71,903 | 32,428 | 6,602 | 4,634 |
| properties of one constituent entered in an intersection's cache | 1,441,636 | 456,839 | 114,571 | |
| of those, entries read again | 619,202 | 175,739 | 65,884 | 7,072 |

On mui-docs 97% of the combined properties are optional in every constituent (`HTMLAttributes` twice in a component's
props), and an optional property never reduces the intersection.

## What changed (`checker_11.rs`)

1. `intersection_property_reduces_to_never` does the part of `createUnionOrIntersectionProperty` that others can
   observe (the lookups, the types of the properties, their intersection, in the same order) and leaves out the symbol,
   its links and the cache entry. A property that is asked for later is created then, from the same symbols and types.
2. A property that a single constituent has is not entered in the intersection's cache, and its flags are not computed
   (they are only read for a combined property).
3. The names are counted by looking the longest list up in a table of the others, and not at all when fewer than two
   lists have names (16% of the intersections of mui-docs).
4. The test for a common declaration builds a set; it is made last, and only for unions, which alone use it.

Types are created in the same order as before, and nothing here instantiates less, so TS2589 and TS2859 do not move. Fewer
symbols are created. A later creation could differ from an earlier one only if what it reads changed in between, so 1
and 2 apply only while no members are being resolved and only to constituents that are object or primitive types; 1
also leaves out accessors, private properties, `Object.defineProperty` declarations, properties whose type is not
stored, or is being computed further up the stack (`instantiated_symbols_resolving`: the outer result replaces the
inner one), and intersections that are not found by their key (a type variable, a product of large unions).
`testdata/regressions/intersection-reduction-properties` asks for such properties after the test, with cases for optional,
deferred, merged, private, accessor and `Object.defineProperty` properties, type variables, primitives and members
still being resolved. The guards for symbols in progress and for large unions have no case of their own.

## Measurements

Linux x86-64, 4 vCPUs, release code without LTO and PGO, base against new, interleaved. Instructions are exact counts
(qemu) with one checker; wall, CPU and peak RSS are medians of 5 (one checker) or 7 runs. Output identical everywhere.

| project | instructions | wall / peak RSS, 1 checker | wall / CPU / peak RSS, default | wall / CPU / peak RSS, `--fast` |
| --- | ---: | ---: | ---: | ---: |
| mui-docs | -3.84% | -3.8% / -6.4% | -5.3% / -5.1% / -6.9% | -4.0% / -4.1% / -7.8% |
| supabase-studio | -0.13% | -1.6% / -0.7% | -1.7% / -2.0% / -1.3% | -2.4% / -1.7% / -1.9% |
| t3code-server | -0.08% | +0.2% / -0.2% | -0.4% / +0.1% / -0.3% | -0.1% / -0.4% / -0.4% |
| webpack | +0.10% | -0.6% / +0.4% | -1.5% / -1.5% / -0.1% | -0.6% / -0.7% / +0.4% |

## Measured and rejected

- A table for the relation cache's 8-byte `Pair` slots with linear probing and no control bytes, so that a lookup reads
  one cache line (the idea left in notes/linux-x86-round.md). Instructions -0.18% on t3code-server and supabase-studio;
  wall with one checker -0.3% / +0.5%; with four checkers +3.1% / +4.6% wall and +2.7% / +5.8% CPU (7 interleaved
  pairs, seen in two runs). Likely cause (not measured, the machine has no cache counters): about half of the lookups
  find nothing, `hashbrown` answers those from its control bytes, an eighth of the memory, and a table of slots alone
  reads the slots every time.
