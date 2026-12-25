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

The call goes on the list of deferred nodes of its file. The checker that checks the file clears the signature and checks
the call in full, so each error is found once, by the checker that reports it. Checkers that only use the file never look
at the arguments. The same rule holds for the file's own checker: a type must not depend on who computed it, or the output
would depend on which checker got which file.

## Where tsgo reports something else

An argument can make a declaration circular (TS7022, TS7023, TS7024): `function a() { return wrap(() => a()) }`. Leaving the
argument out finds a type where tsgo reports an error. The arguments of a call are therefore evaluated as in Go if they
name a declaration around the call that has its type from its initializer or body (`can_come_back`, a search of the
source text). That covers direct recursion. It does not cover a way back through another declaration:
`testdata/regressions/type-only-differences` has two functions that refer to each other, each in an argument, and a
variable whose type is named by the parameter type of a function that the argument calls.

A loop is another way back: `while (text) { const match = /x/.exec(text)!; text = match[0]; }` is circular for tsgo, since
the type of `text` at the call includes what the loop assigns. A review found that `--fast` accepted such loops, with
nothing else to report about them. The arguments of a call inside a loop are now always evaluated
(`testdata/regressions/type-only-own-names/loops.ts`).

In a circle that also runs through other places than arguments, leaving one out changes where it is entered: tsgo and
`--fast` can then report it at different declarations, or `--fast` reports one more. Generated circular programs do this
now and then. 8,400 generated programs in which tsgo finds no circular type had the same output.

The search at first looked only for `name`, `this.name` and `Class.name` on one line, and missed the circular
declarations of `testdata/regressions/type-only-own-names` without a word: `this` and the member on two lines, `this!.name`,
`this["name"]`, `{ name } = this`, another instance of the class, `Namespace.name`, a module that imports itself. It now
takes every place where the name of a class member is a word of its own, `this` and the class as values, and for variables
and functions also `x.name` where `x` is a namespace around the declaration or an imported one.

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
