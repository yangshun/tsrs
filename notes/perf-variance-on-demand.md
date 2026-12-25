# perf-variance-on-demand: variances measured per type parameter, or shared between checkers (2026-12-25, rejected)

`getVariances` measures every type parameter of a generic the first time two of its instantiations are compared or one
is inferred to another: it compares the generic instantiated with marker types, up to three times per parameter, which
resolves the members of all of them. With `--fast` every checker does that for itself. Share of the CPU time of the
whole run spent measuring, on 66b3c56:

| project | 1 checker | 14 checkers | 14, generics that cannot reach themselves |
| --- | ---: | ---: | ---: |
| drizzle-orm | 36.3% | 71.2% | 0.6% |
| mui-docs | 9.2% | 30.2% | 1.9% |
| xstate-main | 3.7% | 23.5% | 2.3% |
| mikro-orm | 3.8% | 20.4% | 0.5% |
| cal-diy | 6.1% | 17.8% | 4.4% |
| supabase-studio | 1.1% | 4.6% | 0.9% |
| sentry | 0.6% | 3.3% | 0.3% |
| t3code-server | 0.3% | 1.2% | 0.1% |

It is the largest repeated item left on the first five. Two ways to avoid it were built, and neither keeps tsgo's
answers.

## Why the answers change

While tsgo measures a generic, every comparison of two of its instantiations counts as "maybe". Two things rest on that:

- Variances of generics that refer to each other. In `Route<T> { handler: Handler<[], string, T> }` and
  `Handler<Args, Ctx, Result> { call: (...args: Args) => Result; route?: Route<Ctx> }`, `Ctx` is independent, because
  tsgo finds the circle between the two whole generics. Which circles there are depends on all their type parameters.
- Every type that is resolved for the first time during a measurement keeps what it saw: a conditional type such as
  `G<number> extends G<string> ? "yes" : "no"`, the return type of an unannotated method, the check of the type
  arguments in `typeof f<A<T>>`.

`testdata/regressions/variance-circles` has programs for both; each rule below fails on some of them.

## Per type parameter

`variance_at(symbol, i)` measured one parameter when a comparison or an inference read its variance. Identical
arguments did not need it, and after a failed comparison one unreliable variance was enough. With 14 checkers on 4
vCPUs (median wall and CPU time, peak RSS against 66b3c56):

| rule | drizzle-orm | mui-docs | cal-diy | mikro-orm |
| --- | ---: | ---: | ---: | ---: |
| whole only in the file that declares the generic | -31 / -32 / -25% | -5 / -6 / -10% | -5 / -5 / -2% | -3 / -1 / -2% |
| and whole when another measurement is in progress | -5 / -7 / -11% | -5 / -5 / -7% | -1 / -2 / -2% | -3 / -2 / -1% |

- The first rule passes both test suites and prints the same on every catalog project. But it overflows the stack on
  three generics that refer to each other (the restart at the first of them never comes back to where it started), gives
  false errors on `Handler` above, loses ordinary ones, and the answer depends on the file a checker saw first, so that
  identical runs differ.
- Measuring whole from the first restart on keeps drizzle-orm's gain and gives tsgo's variances on 12 catalog projects
  (about 6,600 type parameters), but still fails three of the programs.
- The second rule still fails where a type is resolved for the first time.
- Exact would be: only for a generic that cannot reach itself through its declarations. That is the last column of the
  first table.

A comparison with tsgo's variances is not enough to judge such a change, nor are the suites. The programs are.

## Shared between checkers

A prototype published the variances of an outermost measurement to the other checkers. Wall time at 14 checkers:
drizzle-orm -42%, cal-diy -18%, mui-docs -10%, mikro-orm -7%. Bounds from a simulation of 14 cores, in which finished
variances of other checkers cost nothing (check pass, two runs): mui-docs -33 / -37%, cal-diy -17 / -31%, mikro-orm
-11 / -16%, supabase-studio -4 / -6%, vscode -2 / -1%, t3code-server -1 / -2%.

A checker that takes the variances resolves the types above later, outside a measurement, and gets another answer than
one that measures. Which checker is first depends on timing. The prototype became exact when it did not publish a
measurement that read an unfinished one, added a diagnostic, met a circular resolution, or began while a member table
was half built; it then published 128 ms of about 3 s on mui-docs, 772 of 1,600 ms on cal-diy, and 287 of 760 ms on
drizzle-orm.

A second version gave each measurement its own marker types and relation caches, so that every checker gets the same
answer. It was exact on all projects and wrong on small programs: notes/perf-shared-variances.md, which also has a trace of what
a safe rule would save.

Not tried: one checker of its own that measures for all others and checks no file. No other checker would then resolve
a type during a measurement, and runs would agree with each other. But they would differ from tsgo wherever a type
rests on what it saw, always and not only in some file order.
