# Large unions and very long functions: four slow spots in the checker

Summary of one profiling round on 2026-12-25, kept for reference. Nothing links to this file, so it can be deleted.
Base `53c59aae` (main after #1499), Apple M2 Pro, 16 GB, with other programs running.

## In short

- The question was whether a big compile-time win is left. For ordinary projects this round found none: their time is
  spread thin over the whole checker, and this branch does not change their run time.
- Four places in the checker did far more work than needed on unusual code. This branch fixes them, with the same
  output as before.
- The largest gain on published code is in checking typescript-eslint's type declarations: 0.77 to 0.25 s for v5 and
  0.63 to 0.42 s for v8.
- It is not ready for a pull request yet; see [what is left](#what-is-left).

## Who gets faster

| code | where it occurs |
| --- | --- |
| typescript-eslint's type declarations | projects that import them and set `skipLibCheck: false`, for example ESLint plugins |
| a type guard such as `node is C & Extract<Node, { type: T }>` over a union of 200 or more types | any project |
| a function with hundreds of branches on one variable | rare, for example generated code |
| hundreds of tests like `x.kind === 'a' \|\| x.kind === 'b'` in one expression | rare, for example generated code |

For everyone else, two settings that exist already do far more: `--fast` (vscode 2.01 to 0.91 s, `bench/RESULTS.md`)
and `skipLibCheck` (Void's kitchen-sink playground, 0.82 to 0.08 s).

## Results

Default mode, old and new version taking turns, median of 9 runs (25 for Void's API). Both were built the same way
(release, thin LTO, no PGO), so compare the two versions with each other and not with `bench/RESULTS.md`.

| case | wall | instructions | peak RSS |
| --- | ---: | ---: | ---: |
| `@typescript-eslint/utils` 5.62.0, declarations | 772 → 253 ms (-67%) | 12.94 → 4.23 G (-67%) | 152 → 152 MiB |
| `@typescript-eslint/utils` 8.56.1, declarations | 631 → 421 ms (-33%) | 10.73 → 7.16 G (-33%) | 177 → 177 MiB |
| generated: type guard over a union of 200 types | 667 → 242 ms (-64%) | 10.66 → 3.67 G (-66%) | 129 → 129 MiB |
| generated: 900 `if ... else if ...` on one variable | 2,127 → 520 ms (-76%) | 34.75 → 8.69 G (-75%) | 29 → 30 MiB |
| generated: 400 chained `kind` tests | 424 → 98 ms (-77%) | 8.26 → 1.40 G (-83%) | 41 → 41 MiB |
| Void `platform/packages/api` | 501 → 504 ms (noise) | 16.30 → 16.20 G (-0.6%) | 472 → 473 MiB |
| Void `platform/packages/dashboard` | 162 → 162 ms | 5.22 → 5.20 G (-0.5%) | 210 → 210 MiB |
| Void `playground/kitchen-sink` | 815 → 821 ms (noise) | 14.82 → 14.75 G (-0.5%) | 499 → 499 MiB |
| Docusaurus | 90 → 88 ms (noise) | 2.10 → 2.09 G (-0.4%) | 103 → 103 MiB |

With `--fast` the last four are level too: wall time within noise, 0.1 to 1.9% fewer instructions.

The type guard case by size of the union, before and after: 100 types 0.08 and 0.05 s, 200 types 0.61 and 0.21 s,
300 types 2.56 and 0.58 s.

## The four changes

All in `crates/tsrs_checker/src`.

1. **Declarations of a combined property** (`create_union_or_intersection_property` in `checker_11.rs`, table size in
   `utilities.rs`). A property of a union or intersection lists its declarations from every member type. Each was
   compared with all before it, as in Go (`AppendIfUnique`). For typescript-eslint v5 that was 2.4 billion comparisons,
   and the function took 72% of the profile. The list is now a `CheckerOrderedSet`, which adds a hash table above 16
   entries.
2. **Shared points of a control-flow walk** (`find_shared_flow` in `flow.rs`, two fields in `flow_types.rs`). A walk
   remembers the points where branches meet, and searched that list from the start at each such point. Past 32 entries
   it now has an index.
3. **Long `===` chains** (`is_union_of_other_literals` in `flow.rs`). In `x.kind === 'a' || x.kind === 'b' || ...` every
   test filtered the whole union of the remaining kinds again, even when nothing in it could match. That case now
   returns at once.
4. **Order of one condition** (`create_union_or_intersection_property`). Go asks first whether the properties have a
   declaration in common, which walks over all of them. That ran 16,000 to 167,000 times per ordinary project. It is
   now asked last, only when the cheap tests pass. The 0.5% on ordinary projects comes from this one.

The output stays the same because:

- change 1 keeps the order of the list and drops the same repeats;
- change 2 finds the same entry, as the index keeps the first one for each point and is cleared when a walk starts over;
- change 3 returns the union itself, which is also what the filter returns when it removes nothing;
- change 4 only reorders tests without side effects.

## Checks

- The declarations of 2,656 published npm packages, checked one by one: same output for all of them (36,443 errors with
  both versions), 1.24% fewer instructions in total. The 12 that looked slowest, up to +3.5% in a single run, were
  measured again and came out between -1.1% and +0.2%.
- About 4,000 random programs, some with very long functions: same output.
- Emitted JavaScript, declarations and source maps of two Void packages (1,741 files): same.
- `testdata/regressions`: 268 of 268 checks pass.
- Tests of every crate that depends on the checker: 1,092 pass, 4 are ignored, 13 fail. The 13 need the reference
  checkout in `ts-ref/`, which was not there.
- `cargo fmt --check`, clippy with warnings denied and `tools/lint/source.mjs` pass.

## Where ordinary projects spend their time

Void's API package with one checker: 14% in the system, and no function of tsrs above 3% on its own
(`instantiate_type_with_alias_worker` 2.5%, `get_type_at_flow_node` 1.9%, `SymbolMap::search_symbol` 1.3%).

Of the 2,656 packages, three more have declarations that take unusually long. `@babel/traverse` (0.25 s) and StyleX
(0.2 s) have no hot spot either. `immutable` (0.46 s) spends much of its time on inference that cannot find anything,
because the target type mentions none of the type parameters being inferred. Skipping that was tried and left out:
15.7% fewer instructions on that file and 6.9% fewer on kitchen-sink, but 0.3 to 0.7% more on three other projects.
Go creates types during those walks, so it would only fit `--fast`.

## What is left

- **Comparison with tsgo, and the conformance suite.** Both need `ts-ref/` and Go. CI runs the conformance suite on a
  pull request.
- **Numbers from `bench/projects.json`**, which `AGENTS.md` asks for. Those projects were not downloaded; Void and
  Docusaurus stood in for them.
- **Overlap with the branch `claude/peaceful-cannon-ckk0u6`** of the same fork, which has change 4 as well and edits the
  same function. Merging the two gives one small conflict there: keep that branch's `single_prop_pending` block. The
  result compiles; it has not been tested or measured.

## Reproduce

Time, instructions and peak RSS on macOS:

```sh
cargo build --release -p tsrs_cli --config 'profile.release.lto="thin"' --config 'profile.release.codegen-units=16'
/usr/bin/time -l target/release/tsrs -p <dir>
```

For typescript-eslint, `<dir>` has this `tsconfig.json` and a `node_modules` with the package:

```json
{
  "compilerOptions": {
    "strict": true,
    "skipLibCheck": false,
    "target": "esnext",
    "module": "esnext",
    "moduleResolution": "bundler",
    "lib": ["esnext", "dom", "dom.iterable"],
    "types": [],
    "noEmit": true,
    "jsx": "react-jsx"
  },
  "files": ["node_modules/@typescript-eslint/utils/dist/index.d.ts"]
}
```

The generated programs come from this script:

```js
// node cases.mjs <out dir>
import fs from 'node:fs';
const list = (n, f, sep) => Array.from({ length: n }, (_, i) => f(i)).join(sep);

const guard = (n) => `export interface Loc { line: number; column: number }
export interface Base { loc: Loc; range: [number, number]; parent: Node }
${list(n, (i) => `export interface K${i} extends Base { type: 'K${i}'; f${i}: string; body: ${i % 3 ? 'Node[]' : 'Node | null'} }`, '\n')}
export type Node = ${list(n, (i) => `K${i}`, ' | ')};
export type Type = Node['type'];

export const isNodeWith = <T extends Type, E extends Extract<Node, { type: T }>, C extends Partial<E>>(type: T, conditions: C) => (node: Node | null | undefined): node is C & E => node?.type === type && Object.entries(conditions).every(([k, v]) => (node as any)[k] === v);
`;

const branches = (n) => `declare function use(x: unknown): void;
export function f(x: string | number | boolean | undefined) {
${list(n, () => `if (typeof x === 'string') { use(x); } else if (typeof x === 'number') { use(x); }`, '\n')}
return x; }`;

const kinds = (n) => `type U = ${list(2 * n, (i) => `{ kind: 'k${i}'; v${i}: number }`, ' | ')};
export function f(x: U) { return ${list(n, (i) => `x.kind === 'k${i}'`, ' || ')}; }`;

const compilerOptions = { strict: true, target: 'esnext', module: 'esnext', moduleResolution: 'bundler', noEmit: true, types: [], lib: ['esnext', 'dom'], skipLibCheck: true };
for (const [name, text] of Object.entries({ 'type-guard-200': guard(200), 'branches-900': branches(900), 'kind-tests-400': kinds(400) })) {
  const dir = `${process.argv[2]}/${name}`;
  fs.mkdirSync(dir, { recursive: true });
  fs.writeFileSync(`${dir}/a.ts`, text);
  fs.writeFileSync(`${dir}/tsconfig.json`, JSON.stringify({ compilerOptions }));
}
```
