# `keyof` over a cross product of mapped types (2026-12-25)

`(A | B) & (C | D)` becomes a union of intersections of a few distinct types. `keyof` of that union asks for the keys
of every constituent of every member. A mapped type with an `as` clause caches nothing for that question: each time it
instantiates its name type once per key. mikro-orm's nested `em.create(...)` calls ask it 361,000 times for 11,600
distinct types; repeats from the fourth on were 1.5 s of a 16 s check, 17.7M of 36.9M instantiations, and created
no type.

`get_repeated_index_type` (checker_13.rs) keeps an answer for the length of one `get_index_type_for_union_type` call,
in both modes, once a repeat gave the same type for the same number of instantiations and did nothing else. An answer
charges those instantiations, and a computation that would reach the limit runs, so TS2589 is reported where it was.
Past the limit each computation reports the same TS2589 again, a duplicate the collection drops; it is skipped too.
`testdata/regressions/keyof-cross-product-limit-{under,at,inside}` sit on both sides of the limit, one key apart.

Neither computation may have checked an expression: Go starts the instantiation count over there (the property name
`0`), and an answer that skipped it reported TS2589 too early (`keyof-cross-product-count-reset`). Neither may have
tainted the flow memo: an anonymous type whose members are not resolved yet can look different once another member of
the union has resolved them. No input is known that prints the second difference: `keyof-cross-product-unresolved` has
the shape (a key type that depends on `typeof N` while N's type is being computed), but passes without that guard too, as
did 768 generated variants: in the ones looked at, something had resolved the type before the first `keyof`.

The steady memo (steadymemo.rs, default mode) and `index_type_memo` (`--fast`) keep the answer for a whole union across
requests; this reuse makes the evaluations they still need cheaper. On top of the steady memo mikro-orm takes 3.6% fewer
instructions with one checker and its peak RSS falls 8%.

## Looked at and not done

- Small unions: all of union construction is 3.5% of mui-docs' samples by self time. The largest item is the probe of
  `union_types` (0.6%, a cache miss); the rest is spread over the reduction steps.
- What is left of `keyof` and of `some_property_reduces_to_never` on mikro-orm is each mapped type's first member
  resolution (one conditional type per key), not the number of members of the cross product.
- Finding which members of a new union its named unions account for (the origin type in `get_union_type_worker_inner`)
  by one walk over the sorted lists instead of a hash set, with the set when a reduction removed a member: +0.43%
  instructions on mui-docs, +0.28% on t3code-server.
