# perf-unread-work: a comparison with Go by function, and work whose result nobody reads (2026-12-25)

Two searches for waste, on 53c59aae: where is tsrs ahead of Go by less than its own average, and what does a CLI run
compute that nothing reads. Linux x86-64, 4 vCPUs, one checker unless noted.

## 1. tsrs against Go, function by function

Both compilers were sampled (`perf record -e cpu-clock -F 499 --call-graph fp`), inline frames expanded with
`llvm-symbolizer` (without that, Go's inlined wrappers make most of the ranking false), functions matched by name with
case and underscores removed, and compared in CPU seconds with Go's collector left out.

| project | wall, one checker: Go / tsrs | wall, four | CPU ratio, collector out |
| --- | --- | --- | --- |
| xstate-main | 2.17 / 1.36 s (1.59x) | 2.12x | 0.62 |
| typeorm | 2.26 / 1.42 (1.59x) | 2.06x | 0.62 |
| drizzle-orm | 2.01 / 1.23 (1.63x) | 2.46x | |
| webpack | 3.46 / 2.17 (1.60x) | 2.16x | 0.63 |
| mui-docs | 10.49 / 5.73 (1.83x) | 2.74x | 0.54 |
| vscode | 32.80 / 20.42 (1.61x) | 2.09x | 0.63 |

The port is uniform. On vscode the 156 checker functions above 0.5 s (inclusive) in Go have a median ratio of 0.61 and a
95th percentile of 0.71; the highest is `getFlowTypeOfAccessExpression` at 0.87 (0.62 s in tsrs). What is left:

- Module resolution. Without kernel time its ratio is 0.80 (webpack), 0.91 (mui-docs), 0.92 (vscode), 1.06 (typeorm) and
  1.43 (xstate-main, few samples), against averages of 0.54-0.63. At the average, mui-docs would save about 0.10 s (1.7%),
  typeorm 0.03 s (2%), xstate-main 0.02 s (1.6%) and vscode 0.09 s (0.4%) with one checker. The excess is spread thin over
  path scanning and small tables; the largest single item is `has_relative_path_segment` (18 of 253 ms on mui-docs).
  Both programs make about the same system calls.
- Binding is at 0.73-0.80 of Go, parsing at the average.
- Hash probes (`find`) are at 0.9-1.4 of Go: cache misses on large tables. Growing them is 1.4-4.3% of samples; see
  `perf-memory-traffic-32.md` for what was tried.

I found no checker function that does work the original does not.

## 2. Work nobody reads

`tsc` never prints suggestion diagnostics; only the language server, the API and tests that capture them do. The
checker does the work in every run, in Go too. `ProgramOptions::suggestions_unread` (set by the one-shot CLI and `-b`)
lets the checker leave out the steps that have no side effect:

| step | why leaving it out cannot be seen |
| --- | --- |
| `check_unmatched_jsdoc_parameters` in a TypeScript file | it can only suggest; it parsed JSDoc and walked the body |
| `is_deprecated_symbol` before a suggestion | reads flags and JSDoc only. Kept for an identifier that names a function, where the next test resolves a call's arguments |
| marking symbols as referenced | read only by the unused checks, so kept with `noUnusedLocals` / `noUnusedParameters`. Binding elements are always marked: TS2842 (an unused renaming in a signature without a body) is an error whatever the options say |
| the second walk of an alias chain in `resolve_alias_with_deprecation_check` | repeats what `resolve_alias` just did |

In every mode, `contains_arguments_reference` first looks for `arguments` (or a unicode escape) in the body's text and
walks the tree only when it is there. The walk has a side effect: it resolves an identifier of that name, a label too,
and Go reports the label as a name it cannot find. `testdata/regressions/unread-suggestion-work` pins that.

Kept in the default mode, because they can create types or report errors: `check_contextual_deprecations` (0.9-1.5% of
samples; it computes a contextual type), `check_deprecated_signature` (prints a signature) and the unreachable-code
check (`allowUnreachableCode` unset: 0.1-0.6%; it resolves the signatures of calls on the way).

Instructions, one checker, `perf` profile build, output byte-identical:

| project | before (G) | after (G) | change |
| --- | ---: | ---: | ---: |
| xstate-main | 6.176 | 6.149 | -0.44% |
| typeorm | 6.686 | 6.541 | -2.17% |
| webpack | 11.201 | 10.909 | -2.61% |
| mui-docs | 33.996 | 33.762 | -0.69% |
| vscode | 86.505 | 85.153 | -1.56% |
| date-fns | 3.545 | 3.481 | -1.81% |
| drizzle-orm | 6.103 | 6.062 | -0.67% |
| nuxt | 8.892 | 8.817 | -0.84% |
| playwright | 7.524 | 7.460 | -0.85% |

Nearly all of it is the unread suggestion work: the text check for `arguments` alone gives webpack -0.35%, typeorm
-0.06% and date-fns nothing.

Wall time with one checker, medians of 9 interleaved pairs: webpack -3.8%, typeorm -2.9%, playwright -2.8%, xstate-main
-2.5%, date-fns -2.2%, nuxt -1.3%, mui-docs -0.6%, drizzle-orm 0.0%. With four checkers and with `--fast` this host
drifts by 5% and more between batches, so no wall time is claimed there. Peak memory: -1.9% on webpack, within 1% elsewhere.

With `--fast` the contextual lookup of `check_contextual_deprecations` is left out as well (Go's checker history keeps
it): a further -1.5% instructions on xstate-main, -1.2% on mui-docs, -1.0% on vscode, -0.6% on typeorm and date-fns,
-0.2% on webpack. The conformance suite exercises this with `TSRS_FAST=1`, where
the harness uses the canonical history.

A probe build that logged every type, symbol, signature, instantiation and diagnostic made during the second alias walk
found, over the 15,854 test variants, the suggestion itself 374 times and a merged symbol made again 4 times, nothing
else.

`Types` and `Instantiations` are unchanged; `Symbols` drops by 0 to 64, for merged import symbols that were made twice.

## Measured and rejected

- Alias "referenced" marks, which only emit reads: already once per alias; nothing left to save.
- `is_const_context` (1.3-4.5% with what it calls; 0.3-0.6% is the second call): `check_object_literal` and
  `create_object_literal_type` ask for the same literal, with the check of the properties in between, which can fix
  inferences the answer depends on.
- Formatting errors that `@ts-expect-error` hides (mui-docs 1.6%, xstate-main 2.8% in `report_call_resolution_errors`):
  printing a type can create types.
