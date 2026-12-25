# The steady-state memo: `keyof` and generic-mapped checks under Go-compatible history

`crates/tsrs_checker/src/steadymemo.rs`, `TSRS_STEADY_MEMO`. Base 53c59aaee.

`--fast` has kept answers of `keyof` over large unions, `keyof` over mapped types with an `as` clause and
`is_generic_mapped_type` since the MikroORM work, with rules that are not exact: a hit could count other instantiations
than Go, and a guard on the nesting depth (`< 50`) could hide an error at the limit of 100. This memo does the same under
Go-compatible history with Go's types, type ids and instantiation counts. The argument is in the module comment.

## What it saves

x86-64 VM with 4 vCPUs, builds without LTO, one checker, instructions counted with a qemu plugin:

| project | base Ginstr | memo Ginstr | change |
| --- | --- | --- | --- |
| mikro-orm | 72.026 | 60.385 | -16.2% |
| cal-diy | 30.103 | 30.046 | -0.2% |
| xstate-main | 6.176 | 6.170 | -0.1% |
| t3code-server | 42.008 | 42.018 | 0.0% |
| mui-docs | 33.997 | 34.019 | +0.1% |

Wall time on mikro-orm, median of 5 interleaved runs: 10.33 to 9.46 s with one checker, 4.23 to 3.53 s with the default
four. Peak RSS is unchanged (1020 and 1380 MB). The other projects are within the noise of this machine (2%).

On mikro-orm the hits stand for 18.4M of the 36.9M instantiations. One `keyof` of a large union of remapped
intersections costs about 260,000 instantiations there.

## How it was checked

- `Symbols`, `Types` and `Instantiations` of `--extendedDiagnostics` equal the base's on all five projects.
- `TSRS_STEADY_MEMO=shadow` evaluated every hit again (about 475,000 on the five projects) without a difference.
- `testdata/regressions/steady-memo-*`: the largest input under the instantiation limit and the smallest over it, for a
  mapped type and for a union, and a `keyof` that is steady where it is shallow and runs into the depth limit where it
  is deep. The expected output is tsgo's.
- Each condition was turned off in a scratch build. Storing after one evaluation instead of two fails in shadow mode on
  mikro-orm, cal-diy and xstate-main and changes the output of `steady-memo-mapped-limit-under`; ignoring the depth changes
  `steady-memo-depth-limit`. Without the conditions on active mappers, taint, effects, unfinished members or variance marks
  nothing changed on those projects and fixtures: they cover cases that the argument needs and no known code reaches.

## Measured and rejected

- **One implementation for both modes.** The exact memo costs `--fast` 5% on mikro-orm (47.1 to 49.5 Ginstr): 15 `keyof`
  evaluations of large unions read the cache of a mapper that is active around them, so what they count depends on the
  caller. `--fast` keeps its caches.
- **The literal-tag skip of distributive conditional types** (`try_distribute_conditional_by_ref_arg`) in default mode.
  It is worth 11% on t3code-server (42.1 to 37.5 Ginstr, 9.75M to 6.44M instantiations) and 0 elsewhere, but it saves
  56,631 types that Go creates. Three conditional types over a union of Effect `Rpc`s cost the most. In two of them 93%
  and 84% of the evaluations that end in `never` create a type (the `extends` type with the constituent's own inferences),
  so they cannot be skipped. In the third 0.6% do, but all 32,076 evaluations have different inputs, so there is nothing
  to repeat, and to know that one creates nothing is to look up the type it would create.
- **The alias instantiation memo** (`resolving_alias_memo`) in default mode: at most 3.3% on mikro-orm (60.6 to 58.6), 0
  elsewhere, with 12,423 fewer types than Go.
- **Not resolving the type of a property that cannot be a unit type** (`is_property_of_unit_type`): 0.1 to 0.2%, and it
  leaves types uncreated. **Constant type parameter checks, widening of values without a contextual type, deferred type
  argument checks:** 0.0 to 0.1%.

## A hole found later: parts of a type that are computed twice

The memo is emptied when a cached type is replaced, but only the caches of symbols, expressions and type nodes said
so. A mapped type's name type, constraint, template and modifiers type, a type parameter's constraint, the branches of
a conditional type, `cachedTypes` and the instantiation tables are also computed first and set afterwards, and
computing one can come back to the same type through a circle. The inner request then fills the cache from a type that
is `any` for the moment, clean evaluations are stored from it, and the outer request overwrites it. The memo went on
answering for the first one: `keyof` stayed deferred (`steady-memo-replaced-name-type`), or an error was lost
(`steady-memo-replaced-lost-error`), with `--fast` as well. All these caches now call `note_replaced`, and so do
reduced and apparent types, constraints of indexed accesses, instantiation expressions and the tables for signatures,
iteration types and narrowed types. A build that logged every replaced value over the catalog, the fixtures and 100 small
programs showed that values of reduced unions and instantiation expressions are really replaced; reading the code had
missed both.

Random programs found it: mapped types whose constraint and name type take another branch while a property is `any`,
asked for from the initializers of those properties, with the memo on, off and in shadow mode, and compared with tsgo.
Three simpler generators had found nothing in several thousand programs. With single guards of the memo switched off,
those three noticed 4 of 13, so finding nothing had meant little. mikro-orm, one checker: 55.981 -> 55.920 Ginstr in
default mode, 45.167 -> 45.119 with `--fast`, so the extra clearing costs nothing.
