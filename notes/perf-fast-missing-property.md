# Work that --fast can leave out: members of mapped types, and conditional types that cannot match (rejected)

Base: 90f9438ee. Question: what does `--fast` still do on mikro-orm, supabase-studio, mui-docs and cal-diy only because
Go does it? x86-64 VM with 4 vCPUs, builds without LTO, one checker for instructions (counted with a qemu plugin).

## Where the time goes

notes/mem-never-read-apps.md already found that a checker reads 95% or more of the types it creates, so the search was
for work with a known answer. The work census (`--fast --checkers 1`) and call stacks showed three candidates:

| candidate | share of the check | result |
| --- | --- | --- |
| resolving the members of mapped types (all of it), often to find one or to see whether they are optional | mikro-orm 14.8%, mui-docs 12.8%, cal-diy 3.4%, supabase-studio 3.4% | landed, below |
| React's `LibraryManagedAttributes` and other conditional types whose check type lacks a required property | cal-diy 5.5%, supabase-studio 5.2%, mui-docs 2.3% (that alias alone) | rejected, below |
| `inferTypeArguments` repeated with equal inputs | 3 to 10% by the census | not tried: mostly not real, since for JSX the census key leaves out the attributes, so different calls look equal. The largest real one is vitest's `expect` on mikro-orm, an estimated 200 ms of 7.6 s |

## Members of mapped types

The lazy table of `{ [P in keyof T]: X }` (notes/lazy-members.md) now also serves `{ [P in K]: X }` with `K` a union of 8
or more string literals. Two questions no longer create the members:

- Whether the type is weak: with a `?` modifier it is enough that `T` has a property.
- Which names `somePropertyReducesToNever` has to compare: those of `T`, or the ones of them in `K`.

Instructions with one checker in `--fast`: mui-docs -2.3% (15.7% fewer symbols, peak RSS -2.9%), mikro-orm -0.4%,
cal-diy and supabase-studio +0.1 to +0.2%. That was with mapped types over intersections, which print other errors in some
circular programs and are no longer lazy (`testdata/regressions/lazy-mapped-over-intersection`); leaving them out gave back about 1.3% on mui-docs.
`testdata/regressions/lazy-pick-members` and `lazy-mapped-weak-types` hold the corner cases, with tsgo's output in both
modes.

### Taken back on 2026-12-25

A review compared about 90,000 generated `--fast` programs with tsgo and found 59 with a false, lost or different error
that 53c59aa did not have. All of them have a circle through a mapped type.

- The tables for a union of string literals caused 49. `resolveMappedTypeMembers` computes the template type and lists the
  type that is mapped over before it makes a member; the table left both to the first question about a member, inside the
  type of that member, where the circle then closed. The tables are gone. They cost instructions (0.1 to 0.4% on three
  projects, nothing on mikro-orm). `testdata/regressions/lazy-mapped-key-list`.
- Reading names without the members caused 10. The question made the lazy table, which computes the constraint and the
  type that is mapped over, for a type that nothing else had asked about yet, and left the type unresolved afterwards.
  tsgo lists the members there, once. Names and weakness are now read only when a listing would resolve nothing but the
  members (`mapped_type_listing_is_settled`). Otherwise the members are made, as in tsgo.
  `testdata/regressions/lazy-mapped-listing-order`.

Testing the names only after the table was made, or only outside of type resolutions, left 9 and 6 of the 10.

One thing stays as it was in 53c59aa: `some_property_reduces_to_never` leaves out one mapped constituent and looks its
members up at the end, where tsgo lists all constituents in order. Listing them in order as well was tried. It repaired
six more of the generated programs, which 53c59aa gets wrong too, and cost 1.4% of the instructions and 1.6 to 3% of the
peak RSS on mui-docs.

## Rejected: a conditional type whose check type lacks a required property

`C extends { propTypes: infer T } ? ... : ...` makes an inference context, infers from `C`, instantiates the `extends`
type with the inferences and relates the two, only to find that `C` has no `propTypes`. Looking for the properties that
the `extends` type requires first, and taking the false branch if one is missing, saved 3.9% of the instructions on
cal-diy, 3.4% on supabase-studio and 0.9% on mui-docs and mikro-orm.

Generated programs broke it. Looking at the members of a class or interface while something is being resolved can close
a circle that tsgo never closes there (TS2310, TS2506, TS7022, TS2456 or TS2313 out of nowhere), and not looking where
tsgo does look loses such an error (TS4109, TS2716, TS2502). What tsgo looks at, in this order:

- the instantiated check type, then the instantiated `extends` type;
- for a union, whether a constituent is identical to the check type, which reads the types of leading properties;
- the type arguments only, if both have the same class, interface or alias; otherwise the members, then the types of the
  properties that both have, the parameters and return types of the signatures and the index signatures;
- the constraint of an `infer` type parameter that got no inference, and the defaults of omitted type arguments;
- for a union of object types, the types of the properties that both have once more (`typeRelatedToDiscriminatedType`).

A version that took these steps itself, and gave up where tsgo would go on to a type that was not known yet, no longer
differed on the programs that had broken it. But it saved only 0.2% on cal-diy and nothing on supabase-studio, mui-docs
and xstate-main: React asks for unions of intersections (`MemoExoticComponent | LazyExoticComponent`), and the inference
to those goes through the parameters of the component.

`testdata/regressions/conditional-missing-property` and `conditional-extends-in-progress` hold the programs that broke
it, for whoever tries again.
