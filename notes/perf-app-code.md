# perf-app-code: ordinary application code, one checker (2026-12-25)

What a checker does for each identifier, property access, statement and import on `vscode`, `webpack`, `sentry` and
`typeorm`. No function there has more than about 2% self time, so this round looked for work done per use that could be
done once. Base: 53c59aae. Instructions are single-threaded, counted under qemu-user on x86-64, for builds without LTO
or PGO; output was identical in every run. Wall time is not given: two copies of one binary differed by up to 10% on
the host used, more than the change.

## Landed

| change | vscode | webpack | sentry | typeorm |
| --- | --- | --- | --- | --- |
| An import declaration's module is resolved once (`modulememo.rs`) | -1.66% | -0.35% | -1.39% | -1.80% |
| No suggestion-only work in one-shot compilations | | -2.03% | | -1.18% |
| Spread-override tables only when a spread follows | | -0.14% | | -0.16% |
| The flow nodes found reachable are remembered (`ReachableFlowNodes`) | see below | | | |
| The union front cache and the indexed-access memo also in default mode | -1.17% | -1.27% | -2.97% | -1.12% |

Empty cells were not measured step by step.

- **Import specifiers.** Go resolves the declaration's module specifier for every specifier, most of them twice. vscode
  made 589K resolutions for 114K distinct ones.
- **Reachability.** Go keeps the answers for shared flow nodes and the last one asked for. Checking a function body
  between two top-level statements replaces the last one, and the next statement walks the file above it again, which is
  quadratic. 12,000 calls with a callback: 1.47 -> 0.29 s (Go: 2.34 s). Files of ordinary length gain up to 0.1%.
- **Suggestions.** `tsc` prints none. The command line tells its checkers so
  (`Checker::expect_no_suggestion_readers`). Kept: the deprecation test of a symbol with several declarations, which can
  late-bind its parent (notes/perf-checker-single-base-flag.md), and of a call's signature, whose suggestion prints
  types.

## Built and dropped: skipping flow walks that nothing can narrow

94% of vscode's 3.6M flow walks return the declared type. A summary per flow node (which names the walk above it could
narrow or assign) answered 2.5M of them without a walk: webpack -2.9%, typeorm -2.2%, vscode about -4% instructions. A
review found one difference from tsgo after another, and each guard took some of the gain away; with all of them it was
-0.3% on webpack and -0.8% on typeorm. What a walk does besides narrowing:

- A local captured by an immediately invoked `async` function or generator is narrowed by what is around the call (a
  wrong TS2339 without it).
- `a[key]` with an exported or imported constant `key` is the same reference as `a.name` (a wrong TS18048 or TS2339).
- A compound assignment changes a declared template-literal or string-mapping type to `string` (a TS2322 was lost).
- In unreachable code a loop or `assert(a || b)` gives `never`, not the declared type.
- `a || b` in a condition of an inlined constant changes the printed type of names that do not resolve.
- A walk leaves an entry in the cache of its loop. Without it a later walk goes further and can report TS2563.
- Comparing a property access with `a[k]` takes the type of `k`, and testing whether an assignment is reachable asks a
  `switch` whether it is exhaustive: a skipped walk changes which declaration is found circular first.
- The summary itself was recomputed exponentially for a file with many large `switch` statements.

Not worth another try without a different idea: the walks are cheap (2% of vscode), and these are only the effects found.

## Measured and rejected

- **A memo for expressions checked again.** vscode checks 1.7M of 8.3M expressions a second time, but the repeats that
  give the same type cost about 0.7 s of a 20 s instrumented run in total, spread over all kinds, and the rest is
  contextually typed literals and functions that get another type. webpack: 0.05 s in all. (Property accesses and
  identifiers alone do pay on code with large object types: `expressionmemo.rs`, notes/perf-call-resolution.md.)
- **A memo for name resolution by scope.** The walk up the scopes is 2.8% of vscode with everything it does, but its
  answer depends on where in the scope it starts, deferred contexts and self references. Not built.

## Found, not done

- Long chains of one binary operator are quadratic (`a + b + ...`, 8,000 operands: 0.26 s; `||` chains and large
  destructuring patterns alike): every identifier walks its ancestors in name resolution, `is_in_ambient_or_type_node`
  and the deferred-context test. Go is quadratic there too.
- A reference to a parameter of an immediately invoked function walks the flow through every statement above it: 12,000
  such statements take 3.6 s (Go: 4.2 s).
- JSX attributes: checking each attribute discriminates the contextual type of all of them again
  (`discriminate_type_by_discriminable_items` under `get_contextual_type_for_jsx_attribute`), 8.5% of sentry. The memo of
  contextual types (`contextualmemo.rs`) has since removed most of it.
- `symbolReferenced` (1% of vscode) with `noUnusedLocals` on: a hash table probe per resolved name, all cache misses.
