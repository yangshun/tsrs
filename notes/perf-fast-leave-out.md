# perf-fast-leave-out: work that fast mode could leave out and default mode cannot (2026-12-25, nothing kept)

Question: default mode has to create types in tsgo's order and count instantiations as tsgo does; `--fast` has to give
the same errors with any checker count. What does the checker still do under `--fast` only because tsgo does it?
Projects: t3code-server and opencode-core, one checker and 14. Every candidate got an upper bound first. The one that
was built, passing over inference targets, was rejected after a review.

## Upper bounds

Share of check time (`rdtsc` around the work, outermost occurrences only; the probes cost something themselves):

| candidate | t3code, 1 | opencode, 1 | t3code, 14 | opencode, 14 |
| --- | ---: | ---: | ---: | ---: |
| inference visits that never look at an inference | 6.5% | 10.6% | 8.5% | 6.9% |
| a failed subtype pass when one overload has the right arity | 0.15% | 0.54% | 0.21% | 0.55% |
| structural comparisons that fail and have a missing required property | 1.4% | 1.3% | 1.8% | 1.1% |
| an argument checked again for applicability, same type again | 1.4% | 0.6% | 1.3% | 0.9% |
| the same, another type (nearly all object literals made anew) | 1.7% | 2.6% | 1.8% | 4.2% |

`isSignatureApplicable` checks arguments for 17% to 44% of the run, but nearly all of that is the first check of an
argument (a parameter without type variables is not checked while inferring). Types that are created and never read are
2% to 5% (notes/mem-never-read-apps.md), so lazier instantiation was not pursued.

## Rejected: passing over targets that cannot reach an inference

`inferFromTypes` walks into each target that contains type variables of any kind, a method's own included. 58% (t3code)
and 73% (opencode) of the `invokeOnce` visits end without having looked at one inference. The change computed a superset
of the type parameters that a target mentions (its type arguments, constituents and alias arguments, and what its mapper
gives for the type parameters in scope at its declaration) and returned if none of them was being inferred.
Instructions of `--fast` with one checker: opencode-core -5.6%, t3code-server -5.4%, xstate-main 0.0%; with 14 checkers
-1.7% and -5.0%. Peak memory -1.3% with one checker.

Both suites passed, also in a mode that made the walks and checked that they reached nothing, and so did the catalog
projects. Small valid programs did not (`testdata/regressions/inference-through-constraints`):

- A type parameter that is not inferred stands for its constraint as well. `inferToMappedType` infers to `K` and then to
  its constraint, and the signatures and index signatures of a target come from its apparent type.
- The type of `{ ...b, ...o }` can have the symbol of another declaration and no mapper, with members that mention `T`.
- What a walk reports is an inference priority, which a union with a naked type parameter reads. Making the visit there
  instead of at its first occurrence gives another priority where the recursion limit applies, because the stack is
  another one. The checking mode does not see this.
- Making a visit again is not free of effects: inferring a string literal to `keyof T` makes a new candidate each time.
- A walk resolves members, and with them the return types of unannotated methods. Without it, a circularity error is
  missing and a type is not `any`. Whether the walk was passed over depended on the checker's history, because the type
  parameters in scope at a declaration are filtered once it has been instantiated.

The first two can be repaired. The last one cannot, unless a source with a member whose type is not resolved yet is
walked as well.

## Measured and rejected

- Returning the earlier type when an object literal is checked again and every property has the same type and flags:
  -1.5% types on t3code, but -0.11% (t3code) and -0.13% (opencode) instructions for +0.6% memory. The members are
  checked again anyway.
- The other rows of the table: their upper bounds are below 2%, and an implementation gets part of it.
