# perf-infer-repeat: the second inference walk from a call's contextual type

Goal: large exact cuts in conditional types, instantiation and inference on t3code-server, mikro-orm and
opencode-core. Exact means the same types in the same order, identical `--extendedDiagnostics` counters and
byte-identical output in every mode. One change kept (`TSRS_INFER_REPEAT`, crates/tsrs_checker/src/inferrepeat.rs).

## What was found

A probe around every top-level `inferTypes` walk (key as in infermemo.rs, `rdtsc` time, one checker) showed that repeated
walks cost next to nothing anywhere, except in opencode-core: two walks from a declared return type (Effect's
`HttpApi`, a union of about 30 endpoint groups each holding a union of endpoints) to the return type of the last
`.add(...)` of a chain.

| walk | steps | Mcycles | types created |
| --- | ---: | ---: | ---: |
| `Api` to `HttpApi`, first | 921,964 | 526 | 18,788 |
| the same, second | 917,993 | 363 | 9 |
| `ClientApiShape` to `Api`, first | 362,509 | 262 | 19,023 |
| the same, second | 359,563 | 125 | 9 |

`inferTypeArguments` makes both: one into the call's context, one into the return mapper's. The steps are the pairs of
closely matching endpoints. The inference walk memo cannot store either walk, because each creates types.

## The change

Go's `visited` map lets a walk pass over a pair it has been at, with the inference priority the visit ended with. The
second walk starts with the first walk's entries for the visits that had no effect. The module comment has the argument
that it then does what it would have done; `TSRS_INFER_REPEAT=shadow` checks it visit by visit. The visits that create
the 9 types are made again, so type ids do not change.

`testdata/regressions/return-inference-second-walk` holds a call whose literals widen if the second walk loses its
candidates: with the "had no effect" test removed, it fails in both modes and shadow mode panics.

## Results

User-space instructions, one checker, `release` without LTO, both binaries built the same way (qemu-user, x86-64):

| project | base | new | |
| --- | ---: | ---: | ---: |
| opencode-core | 25.977 G | 24.687 G | **-4.96%** |
| mikro-orm | 72.028 G | 71.914 G | -0.16% |
| xstate-main | 6.176 G | 6.168 G | -0.13% |
| t3code-server | 42.006 G | 41.964 G | -0.10% |

opencode-core's time on a shared 4-vCPU virtual machine, 14 to 16 alternating pairs (its speed drifts by 10% and more, so
the minimum says more than the median; three-run medians there showed -5.5% for a build in which the change never fired):

| checkers | minimum wall | median of the pairs' wall ratios [quartiles] | peak RSS |
| --- | --- | --- | --- |
| 1 | 4.42 s -> 4.25 s (-3.9%) | -10.0% [-14.5, -6.1] | 439 MiB, unchanged |
| 4 (default) | 3.14 s -> 3.01 s (-4.4%) | -2.8% [-5.4, +3.5] | 811 MiB, unchanged |
| 4, `--fast` | 2.76 s -> 2.59 s (-6.1%) | -4.3% [-10.2, -2.3] | 764 -> 765 MiB |

The second walks shrink from 917,993 to 65,654 steps and from 359,563 to 9,934.

## Measured and rejected

- One verdict for the whole first walk (keep nothing if the flow memo's taint frame around it is tainted): never fires
  on opencode-core. A first-time resolution somewhere in a walk of 228,422 visits always reads something unfinished,
  while only 8,145 visits have an effect. Hence the taint counter that each visit compares.
- Letting the inference memo store walks that instantiated, by counting the same instantiations on a hit, or walks made
  while members are being resolved: repeated walks of those kinds are at most 0.6% of a project (opencode-core).
- Keeping visits across walks with the same source, target and priority but other inferences: such repeats are 1.6% of
  mikro-orm, 1.4% of t3code-server and about 5% of opencode-core, nearly all of it in walks that create types again (in
  opencode-core a few walks that create tens of thousands).
- A memo for repeated instantiations that charges the instantiations a repeat would have counted. A walk is stored only
  if it filled no cache, created nothing, read nothing unfinished and used no outer mapper's cache; an entry made inside
  an unfinished member resolution lives as long as that resolution. Shadow mode agreed on every hit of the four
  projects and their counters were identical, so it is exact as far as those show (the suites were not run on it), but
  it does not pay. In mikro-orm's `K extends ProbablyOptionalProps<T>`, evaluated for each key `K`, the extends type
  depends on `T` alone, yet a repeat takes only about 5 instantiations. Instructions against the base:

  | what is kept | mikro-orm | t3code-server | opencode-core | xstate-main |
  | --- | ---: | ---: | ---: | ---: |
  | the last extends type of each conditional root, from 8 instantiations (counters compiled in) | -0.60% | -0.07% | +0.16% | +0.21% |
  | the same, from 2 instantiations | -1.16% | not run | not run | +0.18% |
  | every extends type, by the arguments it can reference | -0.14% | -0.50% | +0.10% | +0.16% |
  | the same and `substituteIndexedMappedType`, by mapped type and index | not run | -0.39% | +0.15% | +0.14% |

- The probe behind it: calls that push a new active mapper, by type and mapper. Counting repeats by the mapper's address
  overstates them: mappers are recycled, so an address names many mappers. Keyed by the mapper's content, calls seen at
  least twice before take 0.2% of the check in t3code-server and opencode-core; in mikro-orm 10.5%, of which 8.4% are
  `keyof`'s (`index_type_memo`'s case); in xstate-main 4.1%, nearly all in `substituteIndexedMappedType`, which is 1.1%
  of an ordinary profile (the probe's own cost inflates short calls).

## Where the rest goes

- mikro-orm: 26% of the samples are under a conditional reached from an instantiation, and 18 of those 26 points are
  `getIndexType` of large unions and intersections, mostly for `IsSubset<T, U> = keyof U extends keyof T ? ...`
  (core/src/typings.ts). What remains is spread over hundreds of conditional roots.
- mikro-orm: 1.7% of the samples wait for the first load of a probe into a conditional root's instantiation table.
- t3code-server: `HandlersServices` evaluates 95,000 conditionals, nearly all false. Each one creates the reference with
  its inferred arguments, which default mode has to keep (type ids); `--fast` already skips them
  (`try_distribute_conditional_by_ref_arg`).

## Gates

- Suite (15,854 cases, all baseline kinds), default and `TSRS_FAST=1`: every case that passes on the base passes. The
  base ran only the 1,737 / 1,746 cases that the changed binary's full runs did not pass; the others cannot be lost.
  The 17 cases that timed out in some debug run (the TS2859 and instantiation-count ones among them) ran again with a
  500 s limit: base and changed binary pass the same ones. `TSRS_INFER_REPEAT=shadow` over the suite: no panic.
- `tools/regressions.sh`, `cargo clippy --all-targets`, `tools/lint/source.mjs`: pass.
- Output on the four projects with one checker, by default and with `--fast`: identical to the base and to TypeScript
  7.1.2; `--extendedDiagnostics` counters identical with one checker. `TSRS_INFER_REPEAT=shadow` on the four projects: no
  disagreement. opencode-core was installed without `ghostty-web` (not used by its `packages/core`; its download was
  refused here).
