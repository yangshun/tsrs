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
2. The flags of a property that a single constituent has are not computed (they are only read for a combined property).
   At first it was not entered in the intersection's cache either; that is undone, see "Every lookup is cached again".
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

One more was found later. Computing the type of a property can come back to the intersection, whose inner request caches
a property made from `any`. Go's outer request replaces it; the test, which stores nothing, left it there. The property
is now created when that has happened, and from the types that the test has read: a type that is returned while it is
computed is not always the one that is stored (`testdata/regressions/combined-property-made-twice`).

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

## Part 2: listing properties without looking each one up

What the profile of mui-docs showed next. Resolving mapped types took 14% of its check (620,480 keys, most of them
`Partial` over 257 to 512 properties), and 1.3M of the lookups of a name in an intersection found nothing, most
of them for two `Partial`s over a union of 214 intersections, asked for 1,276 names each.

1. `properties_of_settled_intersection` (`checker_11.rs`): the lists of the constituents' properties already hold the
   property of every name that one constituent has. Only the names that two of them have are looked up. Before, each
   name was looked up in every constituent.
2. `resolve_mapped_type_members` goes through the properties of the modifiers type and then looked each of them up again
   by name. A key type with the property's own name now brings the property along, and the member table is sized once.
3. `UnionLeaves`: the constituents of a large union of intersections share most of their object types. From the second
   property of such a union (32 constituents or more) on, a name is looked up once in each distinct object type, and the
   intersections made only of types without it are not looked at.

The conditions of part 1 are looser by one step: a type can be read while others are being resolved
(`members_in_progress` tells which), only not while it is being resolved itself. Modules, `Object.defineProperty`
properties and mapped types with a lazy table are still looked up name by name.

A temporary shadow check compared every answer that skips work with the lookup it replaces, and every property left out
of a cache with what later lookups found, over the whole suite and the four projects, in default and fast mode. It found
one mistake in part 1 (a copy made for merged instantiations was not cached) and nothing after that was fixed.
`testdata/regressions/intersection-property-lists` has the cases.

Both parts against the base, measured as above (wall, CPU and RSS are medians of 7 runs, 5 with `--fast`):

| project | instructions, part 1 | instructions, both | wall / CPU / peak RSS, default | wall / CPU / peak RSS, `--fast` |
| --- | ---: | ---: | ---: | ---: |
| mui-docs | -3.85% | -10.92% | -10.5% / -11.0% / -11.3% | -10.6% / -10.7% / -13.2% |
| supabase-studio | -0.14% | -0.82% | -0.1% / +0.5% / -2.1% | -4.9% / -5.7% / -1.8% |
| t3code-server | -0.08% | -0.38% | -1.8% / -1.2% / -0.6% | -1.0% / -1.6% / -0.6% |
| webpack | -0.05% | +0.08% | +1.0% / +0.6% / 0.0% | -2.8% / -2.6% / -0.1% |

The `Types` and `Instantiations` counters are the same as the base's on all four projects with one checker.

## Every lookup is cached again

Part 1 left a property of a single constituent out of the intersection's cache, because the constituent has it anyway and
more than half of those entries were never read on mui-docs. That made sentry, which was not measured above, 19% slower
(83.35 -> 99.17 G instructions with one checker): every request for a name searched all the constituents again. A lookup by
name is cached again. The listing of part 2 still caches nothing, and that is where most of the unread entries came from.

Instructions with one checker, all parts against the base, with that rule and without it:

| project | with | without (now) |
| --- | ---: | ---: |
| sentry | +18.7% | -1.45% |
| mui-docs | -13.36% | -13.20% |
| cal-diy | -2.43% | -2.52% |
| mikro-orm | -1.55% | -1.83% |
| supabase-studio | -1.07% | -1.25% |
| xstate-main | -0.69% | -0.77% |
| opencode-core | -0.51% | -0.75% |
| t3code-server | -0.62% | -0.63% |
| webpack | -0.01% | -0.10% |

Default checkers (medians of 5 runs, 3 for sentry), against the base, with -> without the rule: sentry wall +10.8% -> -1.2%,
cal-diy wall -3.4% -> -4.8%, mui-docs wall -16.0% -> -13.8% and peak RSS -12.2% -> -9.3%. The other measurements in this note
were made with the rule.

## Part 3: counting names without reading the long list

Counting was still 14% of the variance measurements of mui-docs with four checkers. The lists are lopsided: in the pairs
met for the first time the shorter list has 4 to 15 names on average, the longest one of the intersection about 300.

1. `look_up_shared_names`: when the other lists have at most 32 names and at most a quarter of the longest one's, these
   names are looked up in the member table of the longest list's type, and the long list is not read.
2. `first_shared_names_reduce_to_never`: mui-docs reduces 82 intersections of 187 to 398 types, 47,000 names each, that
   are `never` because of one of the first names (a union turned into an intersection). From 2,048 names on, the first
   eight names of the first list are tested before anything is counted, in the order the count would give.

A temporary shadow build with the thresholds lowered to 1 compared the shared names and their order with the full count on
the whole suite and the four projects, in default and fast mode, without a difference.

All three parts against the base (medians of 5 runs; 7 for mui-docs and supabase-studio in default mode):

| project | instructions | wall / peak RSS, 1 checker | wall / CPU / peak RSS, default | wall / CPU / peak RSS, `--fast` |
| --- | ---: | ---: | ---: | ---: |
| mui-docs | -13.34% (part 3: -2.7%) | -9.7% / -9.7% | -15.7% / -15.3% / -11.9% | -15.9% / -16.6% / -12.9% |
| supabase-studio | -1.07% (-0.25%) | -0.6% / -0.8% | -1.2% / -1.4% / -1.8% | -2.9% / -2.3% / -2.0% |
| t3code-server | -0.63% (-0.25%) | -0.7% / -0.5% | +0.2% / -0.3% / 0.0% | noisy |
| webpack | -0.01% (-0.10%) | -0.9% / +0.4% | -1.5% / -0.9% / 0.0% | noisy |

In that `--fast` session the base itself ran 10% to 29% slower on the last two projects than in the one before.

Rejected here:

- Keeping, for each long list of properties, the places of its required ones (so that `getUnmatchedProperty` skips the
  optional ones without reading them: 19M reads on supabase-studio, 13M on mui-docs) and the hashes of its names (for the
  count). Lists repeat 20 times on average on mui-docs. Instructions mui-docs +0.79%, supabase-studio -0.26%,
  t3code-server +0.13%, webpack +0.17%; wall with one checker 0.0% on mui-docs and +1.1% on supabase-studio. The map from
  lists to facts costs what the skipped reads save. The two were not measured apart.
- Answering one relation from another: a pair found related by a stricter relation is related by a looser one, and the other
  way round for a failure. Milliseconds of outermost structural comparisons on t3code-server / supabase-studio /
  opencode-core / mui-docs, one checker: 1,869 / 2,179 / 2,281 / 3,613 in all, 4 / 6 / 4 / 10 of them for a pair that a
  stricter relation had already related, 5 / 1 / 5 / 1 for one that a looser relation had already refused. At most 0.5%,
  before up to four more cache lookups for each miss, and some of these comparisons create types.
- Comparisons repeated to report an error (69 / 11 / 17 / 78 ms) produce its text.
- Not built: passing the relation-cache miss of `isTypeRelatedTo` on to `recursiveTypeRelatedTo`, which looks the same
  key up again (196k to 640k times). The second lookup finds its cache lines loaded; at about 40 instructions each that
  is 0.06% (an estimate).

## Rejected: not reading the types of optional properties (--fast)

A property that is optional in every constituent cannot make the intersection `never`, so its types need not be read for
the test. Go reads them. Leaving them out in `--fast` saved another 3.1% of the instructions on mui-docs and 0.02 to 0.16%
on six other projects, and passed both suites. A review found what the read does besides answering the question:

- it reduces unions before one of their members is tested (notes/open-history-dependence.md, section 7);
- it finds a circle that runs through the property. The errors for it were lost (`type Options = Partial<{ size?:
  Store["size"] } & { size?: () => void }>` with `class Store { size = read(); }` and `read(o: Options = {})`), or the circle was
  entered in the middle later on, with errors in programs that tsgo accepts;
- in an unchecked declaration file such a circle makes the property `any`. Without the read it had a type, and its uses
  had errors;
- it reports TS2590 and TS2589 for types that nothing else asks for;
- a conditional type in it (`[I] extends [never]`) gets the answer from inside the test.

Generated programs that record which property types were read differed from tsgo in 67 of 420 cases, and in 8 of 420
without the shortcut.
