# The type of a declaration without its arguments

`--fast` only, in one-shot compilations and `--build`. Code: `crates/tsrs_checker/src/typeonly.rs`. Off with
`TSRS_TYPE_ONLY=0`.

## The repeated work

A checker that uses `x` from a file which another checker checks needs the type of `x`. If `x` has no annotation it
evaluates the initializer, or for a function the returned expressions. In Go that checks every argument of every call in
them, then whatever those arguments refer to, and so on through the program. Go has a shortcut for one case, an
initializer that is itself a call of a function with a single signature that is not generic (`getQuickTypeOfExpression`):
the type is the return type, so the arguments are not looked at. The same call one level further in, in an object literal,
an array, a returned expression, a `yield`, or as the argument of a generic call, is checked in full.

With several checkers each of them does this for every declaration it uses. In opencode-core one checker needs 5.5 s of CPU
time and 14 checkers together 25: most of the difference was the arguments of calls in other checkers' files.

## What is left out

While a checker computes the type of a declaration (`Checker::for_type_only`: an initializer, the return type from a body,
an `export default` expression, the base class expression), `resolve_call` returns at once for a call or `new` whose type
does not depend on its arguments:

- there is one candidate and it is not generic;
- the call has explicit type arguments, all candidates that take as many type arguments and arguments return one type, and
  so does the signature that tsgo picks when none fits;
- no candidate is generic and all return one type.

With more than one candidate, none may have a type predicate: narrowing asks for the exact overload.

The checker that checks the file clears the signature and checks the call in full (`check_later`), so each error is found
once, by the checker that reports it. Checkers that only use the file never look at the arguments. The same rule holds
for the file's own checker: a type must not depend on who computed it, or the output would depend on which checker got
which file.

## When the argument is checked

The first version put the call on the list of deferred nodes, so its arguments were checked after all statements of the
file. A review found false errors in ordinary code, with nothing circular in it (`testdata/regressions/loop-asked-from-return`):

```ts
export function scan(input: string) {
  if (input === "") return "";
  let state: State = "text", saved: State = "text";
  for (const ch of input) {
    if (state === "comment") { if (ch === "\n") state = saved; }
    else if (ch === "#") { saved = state; state = "comment"; }
    else if (ch === '"') state = state === "string" ? "text" : "string";
  }
  if (saved === "string") state = saved; // --fast: TS2367, "text" and "string" have no overlap
  return finish(saved, state);
}
```

Go keeps the type it finds for a variable at a loop (`flowLoopCache`), and that type depends on which question came first:

- Two variables are assigned from each other. If `state` is asked for first, `saved` is computed while `state` is, from the
  part of its type that is known by then, and that is kept as the type of `saved`.
- The type of a generic call that is assigned is replaced by its constraint in some positions, such as an argument.
- The element type of an array without a type annotation is computed from such an unfinished type and kept.
- After a `finally` block only the normal end of the `try` block counts. Within the block, and at a loop in it, all ends do.

The early `return` makes Go infer the return type, so `finish(saved, state)` asks before the loop is checked. With its
arguments left out the loop asked first. In 7,200 generated functions with loops 111 had another output, 20 of them
without an error in tsgo. Now:

1. Nothing is left out in a function or a file with a loop in its own control flow, or anywhere inside one. The binder
   marks them (`NodeFlags::HasLoop`).
2. Any other call is checked in full before the next statement of the file is, or before the first statement if the file is
   not being checked yet. Its arguments can ask for the return type of another function that has a loop. This waits while a
   type is being computed. An empty stack of type resolutions is not the test for that: like Go, tsrs leaves the resolution
   of the type of `module.exports` on it (`testdata/regressions/type-only-after-module-exports`).
3. A call of a declaration that it is part of is evaluated as in Go. `function f(x: number) { switch (f(x - 1)) { case 1:
   die() } switch (f(x)) { case 1: return 1 } }` is circular, but tsgo does not see it: `x` asks whether the first `switch`
   ends, which is just being found out and therefore settled as "no".

Shared results had the same fault from the start: the checker of `scan`'s file took the return type from another checker
and asked at the loop first. The checker of a file now infers the types of its own declarations itself
(`testdata/regressions/shared-results-loop-order`).

Not covered: a left-out argument in one file that calls a function in a second file whose loop reads a constant of the
first. tsgo prints the same error with 4 checkers and none with one.

## Where tsgo reports something else

An argument can make a declaration circular (TS7022, TS7023, TS7024): `function a() { return wrap(() => a()) }`. Leaving the
argument out finds a type where tsgo reports an error. The arguments of a call are therefore evaluated as in Go if they
name a declaration around the call that has its type from its initializer or body (`can_come_back`, a search of the
source text). That covers direct recursion. It does not cover a way back through another declaration:
`testdata/regressions/type-only-differences` has two functions that refer to each other, each in an argument, and a
variable whose type is named by the parameter type of a function that the argument calls.

A loop is another way back: `while (text) { const match = /x/.exec(text)!; text = match[0]; }` is circular for tsgo, since
the type of `text` at the call includes what the loop assigns. A review found that `--fast` accepted such loops, with
nothing else to report about them. The arguments of a call in a function with a loop are always evaluated
(`testdata/regressions/type-only-own-names/loops.ts`).

In a circle that also runs through other places than arguments, leaving one out changes where it is entered: tsgo and
`--fast` can then report it at different declarations, or `--fast` reports one more. Generated circular programs do this
now and then. 8,400 generated programs in which tsgo finds no circular type had the same output.

The search at first looked only for `name`, `this.name` and `Class.name` on one line, and missed the circular
declarations of `testdata/regressions/type-only-own-names` without a word: `this` and the member on two lines, `this!.name`,
`this["name"]`, `{ name } = this`, another instance of the class, `Namespace.name`, a module that imports itself. It now
takes every place where the name of a class member is a word of its own, `this` and the class as values, and for variables
and functions also `x.name` where `x` is a namespace around the declaration or an imported one.

A second review found 18 more circular declarations that `--fast` accepted
(`testdata/regressions/type-only-imported-names`). An import from the file itself counts wherever one of its names is,
whatever the name is, and any imported name `x` can be the namespace in `x.name`. After `import(...)`, a call or a type,
every `.name` counts. The aliases `import A = N` and the properties of `globalThis`, `window` and `self` are looked at
too. What imports call things is in a table for each file (`ImportNames`): going through the imports for each call made
a file with 6,000 renamed imports take 0.77 s instead of 0.63 (0.58 now). Still not found: a name that another module
gives the declaration, `import { y } from "./barrel"` with `export { x as y } from "./module"` there.

In the default value of a parameter no argument is left out. The type of the parameter is asked for with the signature of
its function, whether that has a return type or not, by a call of the function and by whatever compares its type. That
had both faults: a circle that was not found, and in `export const f = (a = [text(alias), alias]) => 0; export const alias =
f;` one that tsgo does not report.

JavaScript files are excluded: the properties of an object there can come from assignments anywhere in the file, which makes
cycles through arguments common.

A call with an error can get another type: tsgo then takes the signature with the longest matching parameter list, whatever
its number of type parameters, and does not fill defaults into missing type arguments. The first version ignored that. Two
`.types` baselines changed in fast mode (`genericCombinators2`, `recursiveTypeRelations`), and a declaration with such a call
got errors at its uses that tsgo does not report. The comparison with tsgo then looked at the error baselines only. Now
the arguments are evaluated if that signature returns something else (`failed` and `passed` in
`testdata/regressions/type-only-evaluation`).

With these rules no baseline of the compiler suites changes in fast mode. Without the search for names two did
(`circularReturnTypeThroughCallbackArgument`, `jsElementAccessAssignmentChainCheckOrder`).

## Errors that tsgo throws away

The text of an error can need a type that is computed for it, and that can find an error, whose text needs another type.
At the third level tsgo throws the error away (`maxSerializationLevel`) but keeps the types, so nothing reports it later.
Whether that happens depends on what was computed before. Leaving out an argument changes that in both directions:

- What the argument refers to is first computed inside such a text. The error was lost, in some runs or in all
  (`testdata/regressions/type-only-discarded-errors`, and 4 of 4,472 generated programs). The same loss occurs without
  type-only evaluation if the checker has another file first, also in tsgo, so with `--fast` it varied between runs.
- tsgo looks at the argument inside such a text, `--fast` on its own. The error is then reported, the same in every run
  (`nested.ts` there).

Now a checker remembers the place of an error that it throws away in a file that it has not checked. Before it checks the
file it drops the results between the statement and that place (`forget_discarded_errors`), so that the check finds
the error as if the file came first. Errors thrown away while their own file is checked stay lost, as in tsgo.

Tried instead: a higher limit under the canonical history. With 3, 4, 8 or 16 levels, programs in one file whose errors
nest that deep print other lines than tsgo, and mostly more (9 errors became 10 to 13, 41 became 48 to 57).

## Measurements

Linux x86-64, 4 vCPUs, `perf` profile build, `--fast`, medians of 3 interleaved pairs, output byte-identical in every run.
14 checkers is what `--fast` starts on a machine with 14 cores; on this one read the CPU column.

| project | checkers | wall | CPU | peak RSS |
| --- | --- | --- | --- | --- |
| opencode-core | 14 | 6.09 → 3.56 s (-42.1%) | -43.9% | 1566 → 1074 MB (-31.4%) |
| opencode-core | 4 | 3.13 → 2.18 s (-24.4%) | -25.7% | -16.3% |
| t3code-server | 14 | 5.00 → 4.63 s (-7.6%) | -8.9% | -4.6% |
| t3code-server | 4 | -6.1% (fastest runs) | -4.8% | -4.0% |
| supabase-studio | 14 | -2.2% | -2.7% | -0.3% |
| supabase-studio | 4 | -2.5% | -3.1% | -1.2% |
| mikro-orm | 14 | -1.0% | +0.9% | +0.3% |
| cal-diy | 14 | +2.0% | +1.5% | -0.9% |
| mui-docs | 14 | +2.2% | +1.2% | +0.6% |

xstate-main, drizzle-orm, webpack, nuxt, storybook and typeorm with 4 checkers: within the noise of this machine.

The first look at a call and the check of its arguments are now two steps, which costs something and saves nothing with
one checker. Instructions, `--fast --singleThreaded`: t3code-server +0.84%, typeorm +0.55%, supabase-studio +0.32%, nuxt
+0.31%, storybook +0.26%, mui-docs, cal-diy and xstate-main +0.1%, drizzle-orm, mikro-orm and webpack 0.0%, opencode-core
-0.31%. The rule is still the same with one checker, so that the output does not depend on the number of checkers.

## Tried and left out

- Leaving out the comparison of the arguments of a call with one generic signature (they are still inferred from): saves
  a little more (opencode-core -5% wall, t3code-server -4%, both with 14 checkers), but a call with an error then gets
  another type in 8 tests of the compiler suites.
- The operands of comparisons and the conditions of `?:`: no gain.
- `getQuickTypeOfExpression` for every expression in such an evaluation: no gain on top of this.
- Evaluating in full in the file's own checker only: faster with one checker, but then the output depends on which checker
  got which file.

## Why not in default mode

Default mode reproduces Go's order of evaluation, including the circularity errors above and the TS2589 limit, which counts
the instantiations of the arguments in the statement that first asks for the type.
