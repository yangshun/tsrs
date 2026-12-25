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

Nothing is left out if the question comes from the file itself or from a file of the same **import circle**: files that
import each other, directly or through others (the strongly connected components of the import graph,
`Program::import_circle`; scripts and files with global or module augmentations count as imported by all). There every
argument is evaluated when tsgo does it. If a checker has left something out in a circle and then gets one of its files
to check, it evaluates that first (`check_postponed`). So each error is found once, by the checker that reports it, and
a checker that only uses a file never looks at the arguments in it.

## Why nothing is left out in the circle

It matters when an argument is evaluated. The first versions left arguments out in the file that is being checked as
well and came back to them later. Reviews found false errors in ordinary code, with nothing circular in it
(`testdata/regressions/loop-asked-from-return`):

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
arguments left out the loop asked first.

The argument that asks need not be in the function with the loop. It can be in another function, in a constant, or in
another file: `export const texts = [report(run(3))]` in one file, and the loop of `run` in a second one that reads
`texts.length`. Three rules in turn missed such cases, and each repair was found incomplete by the next review:

1. evaluate everything in functions with a loop, and other calls before the next statement of the file;
2. also evaluate a call that names the declaration it is part of, found by a search of the source text;
3. note the places of errors that tsgo's limit throws away (below), and compute them again.

What an argument can refer to is bounded by what its file can refer to, though. tsgo checks a file after the files that
it imports. So only the arguments in files that import the file being checked in turn can ask for something in it before
its own statements do, and these are the files of its circle. The rule needs no search for loops or names.
`testdata/regressions/type-only-import-circles` has the programs of the reviews. In 524 generated and hand-written
programs `--fast` with one checker now prints what tsgo prints; with rules 1 to 3 it was wrong in 17 of them.

Shared results had the same fault from the start: the checker of `scan`'s file took the return type from another checker
and asked at the loop first. Declarations of the circle are therefore not imported while one of its files is checked
(`testdata/regressions/shared-results-loop-order`).

## Where tsgo reports something else

An argument can make a declaration circular (TS7022, TS7023, TS7024): `function a() { return wrap(() => a()) }`, or two
functions that each call the other in an argument. In the circle of its file that is reported as in Go. A file outside
the circle can ask first: the declaration then has the type that it has without the circle, where tsgo has `any`, and an
error that depends on it can be there or not, depending on which checker got which file.

To keep that rare, an argument that names the declaration it is part of is evaluated for such questions too
(`can_come_back`, a search of the source text). It takes every place where the name of a class member is a word of its
own, `this` and the class as values, for variables and functions also `x.name` where `x` is a namespace around the
declaration or an imported one, every name that is imported from the file itself, every `.name` after `import(...)`, the
aliases `import A = N`, and the properties of `globalThis`, `window` and `self`
(`testdata/regressions/type-only-own-names`, `type-only-imported-names`). What imports call things is in a table for
each file (`ImportNames`): going through the imports for each call made a file with 6,000 renamed imports take 0.77 s
instead of 0.63 (0.58 now). A way back through another declaration, or through a name that another module gives the
declaration, is not found.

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
At the third level tsgo throws the error away (`maxSerializationLevel`) but keeps the types, so nothing reports it
later. Whether that happens depends on what was computed before. While arguments were left out in the file that is being
checked, `--fast` lost such errors or had more of them than tsgo (`testdata/regressions/type-only-discarded-errors`). A
version that noted the place of an error it threw away, and dropped the results around it before it checked that file,
was wrong in other programs.

With the circles one checker prints what tsgo prints in all 139 programs of the review of these errors, in every order
of their files. With several checkers an error is still lost if a checker comes to it three levels deep in a file that
it checks later (`notes/open-history-dependence.md`, section 8).

Tried instead: a higher limit under the canonical history. With 3, 4, 8 or 16 levels, programs in one file whose errors
nest that deep print other lines than tsgo, and mostly more (9 errors became 10 to 13, 41 became 48 to 57).

## Measurements

Linux x86-64, 4 vCPUs, build without LTO, medians of 5 interleaved rounds, output byte-identical in every run. 14
checkers is what `--fast` starts on a machine with 14 cores; on this one read the CPU column. The base is 53c59aa. Both
versions against it have the other changes of December 2026 too: one leaves arguments out everywhere, which was wrong,
one evaluates the import circle.

| project | checkers | | wall | CPU | peak RSS |
| --- | --- | --- | --- | --- | --- |
| opencode-core | 14 | left out everywhere | 5.20 → 2.92 s (-44.0%) | -45.7% | 1590 → 1041 MB (-34.5%) |
| | | circle as in Go | 5.54 s (+6.5%) | +3.7% | +2.7% |
| opencode-core | 4 | left out everywhere | 2.45 → 1.81 s (-25.6%) | -26.9% | -18.8% |
| | | circle as in Go | 2.48 s (+1.4%) | -3.0% | -2.7% |
| t3code-server | 14 | left out everywhere | 4.34 → 3.64 s (-16.2%) | -16.4% | -11.2% |
| | | circle as in Go | 3.57 s (-16.3%) | -16.7% | -11.7% |
| t3code-server | 4 | left out everywhere | -9.3% | -9.6% | -5.6% |
| | | circle as in Go | -10.0% | -10.2% | -5.7% |
| mui-docs | 14 | left out everywhere | 3.35 → 2.54 s (-22.7%) | -24.9% | -18.0% |
| | | circle as in Go | 2.56 s (-22.5%) | -22.7% | -17.2% |
| cal-diy | 14 | left out everywhere | 3.28 → 3.03 s (-10.1%) | -9.9% | -7.4% |
| | | circle as in Go | 2.99 s (-8.2%) | -8.3% | -5.4% |

Only opencode-core loses, and it loses everything: 262 of its files are one circle, and most of the time is in the
arguments of a few calls in them (`resolve(pre)` in `plugin/internal.ts` and `Service.of({ ... })` in about 40 files).
It is slower than the base with many checkers because the results of other checkers are not taken there either; the base
took them, and has false errors for it in `testdata/regressions/type-only-import-circles`. The other circles of the
catalog are small (t3code-server 17 files, supabase-studio 4,495 that a router registers globally, cal-diy 1,175) or
cheap.

A finer rule could win that back: circles of top-level statements instead of files. An argument in a statement from
which no path of names leads to the file being checked cannot ask for anything in it.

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
- Evaluating in full in the file that is being checked, but not in the other files of its circle: false errors at loops
  when an argument in one of them comes back to the file.
- Evaluating in full only for a file with a loop whose variables are assigned from each other. opencode-core has 3 such
  functions among 213 with loops, so it would cost nothing. But then the circular types of a circle (TS7022, TS7023) are found
  or not, depending on which of its files a checker takes first.

## Why not in default mode

Default mode reproduces Go's order of evaluation, including the circularity errors above and the TS2589 limit, which counts
the instantiations of the arguments in the statement that first asks for the type.
