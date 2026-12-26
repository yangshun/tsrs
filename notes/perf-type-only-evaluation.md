# The type of a declaration without its arguments

`--fast` only, in one-shot compilations and `--build`. Code: `typeonly.rs` (what is left out) and `statementgraph.rs`
(what a statement can lead to) in `crates/tsrs_checker/src`; `crates/tsrs_compiler/src/statementgraph.rs` finds the
edges. Off with `TSRS_TYPE_ONLY=0`.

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

In the file that is being checked nothing is left out, so each error is found once, by the checker that checks the file,
and a checker that only uses a file does not look at the arguments in it. In other files an argument is left out unless
it can matter when it is evaluated.

## When it matters

The first versions left out every such argument, also in the file that is being checked, and came back to it later.
Reviews found false errors in ordinary code, with nothing circular in it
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
`texts.length`.

The loop is one case of a rule that covers all: **the order of the questions matters only where Go reads something that
is still being computed and keeps an answer made from it.** If all that an argument leads to is finished when it is
read, it makes no difference who asks first, or whether anybody does. Three things follow from that.

**What can lead back is evaluated.** The files that import each other in turn, directly or through others, are an
*import circle* (a strongly connected component of the import graph, `Program::import_circle`; scripts, files with
global or module augmentations and those with `export as namespace` count as imported by all). For each circle there is
a graph with a node for each top-level statement and an edge to every statement that a name in it can mean. An argument
in a file of the circle that is being checked is evaluated as in Go if its statement can lead back to itself, to a loop
in the file that is being checked, or to a file outside the circle that comes later in the program. A file that is in no
circle has a graph of its own statements.

**The order of the files answers the rest.** tsgo checks a file after the files that it imports. If a file outside the
circle comes before the one being checked, so does everything it leads to, and tsgo has finished all of it. If it comes
later, its arguments are evaluated.

**A fresh checker takes over if that was not enough.** Names do not say everything: a type can lead somewhere without a
name, a global declaration can be anywhere, and what comes first can depend on the number of checkers. So the checker
notes where Go reads something unfinished. If an answer that is kept is made from it, and something that was left out
leads there, the checker is replaced by a new one, which leaves nothing out in import circles and checks the file again.
If that is not enough either, or if the place is not in the graph, the next one leaves nothing out at all (`LeaveOut`,
`Checker::must_be_replaced`, `replace_checker` in `checkerpool.rs`).

An answer about an instance of a generic declaration counts only if what was left out leads to the declaration and to
everything that the instance is made of (`Subject`). Nobody else can have asked for it.

**Checkers do not take the files in program order.** With work stealing a checker can get a file after one that comes
later in the program. If it has made an answer about the earlier file from something unfinished, or has found one of the
errors named below in it, the file is marked, and a new checker takes it (`must_be_first`). In a circle of declarations it
makes a difference where it is entered. So the new checker first checks those files of the import circle that tsgo checks
before this one and that ask first for what the answer was about, according to the graph (`check_files_before`). Without
that `testdata/shared-results-unfinished` had a TS7022 that tsgo only prints if it checks the two files of the circle with
different checkers. No project of the catalog needs it.

**Nobody takes such an answer from another checker.** Once a checker has made one, or has found a circle, it publishes
nothing more for the others (`publish_nothing_more`, `notes/design-shared-results.md`). That is stricter than needed, as
the answer is in doubt for few of them. But a result says nothing about what it was made from.

**The errors in a file are those of one order.** A checker that takes a result from another one does not find the errors
that belong to it. So an error that a checker finds in a file that comes later in the program is added to the errors of
that file (`add_diagnostic_while_sharing`), and appears in every run, whoever takes the file. If the file's own checker
finds other errors, since it asks in another order, the file must not get both. So:

- an error is not added if there is one with the same code at the same place. The types in the message can differ;
- a checker that has met a circle, a loop or a limit can have found an error because of its order. A file gets such
  errors only if its own checker finds none at all, and then those of one checker (`CrossFileDiagnostic`). To drop them
  would be right too, but a program could then have errors in one run and none in the next. Always added are the errors
  about the `Promise` that an async function returns, as nothing in its file asks for that if it has no `return`;
- a new checker knows which files the one before it has finished, and adds nothing to them.

Before that, three of the programs in `testdata/one-order-per-file` had errors that tsgo does not print together, in 19 to 40
of 40 runs with 2 checkers. Two of them were wrong at 53c59aa too, in 13 and 17 of 40 runs with 4 checkers. The other two,
`function-in-two-orders` and `instance-in-two-orders`, go wrong if errors about returned types or about instances of
something generic are always added.

A checker that has left something out in a circle and then gets one of its files evaluates first what leads to a loop in
that file, in the order in which it was put off (`check_postponed`). What only a file later in the program asks for,
tsgo asks for after the check of this file: that waits, or is evaluated by the check in its place if it is in the file
itself (`check_in_place`). It does not wait if a statement of this file refers to it and comes before the loop
(`Questions::come_before_loop`): the type that this statement gets is known by then, so nothing would ask for the rest
before the loop. `testdata/loop-asked-for-early` had a false TS2367 because of that, in 1 of 100 runs with 4 checkers
(53c59aa: 12). What a checker has left out in other circles is followed by the imports of their files (`ReachedFiles`).

Only the pass that checks the types leaves something out. If something comes after it that needs the checkers
(declarations, `--incremental`, emit), a replaced one is kept for the files that it has finished. Otherwise it is freed.

### What is read before it is finished

These are the places. Each calls one of the `note_` functions of `typeonly.rs`:

- a circle of declarations: their types, return types, alias targets, base types, members of a mapped type. A
  declaration that only leads back to itself has one entrance, so nobody can come in from another side. It counts if the
  computation of something else that is kept has begun in between (the values of an enum, a table of members), or if it
  is resolved again for the argument of a call: of `const a = [f(a)]` the first one who asks gets the type of the array,
  and the others `any`;
- a circle of base constraints, if it is more than a single one. In a single circle every type is found to be circular,
  whichever is asked for first. In `A extends B | C, B extends A, C extends B` that holds for `C` only if it is not `A`;
- the type of a variable at a loop, if something else that is kept is made from it: the type of another variable there,
  a return type or type predicate, the type of `typeof x`, the parameters of a function expression, the signature of a
  call in a condition, the types of the clauses of a switch. A walk that comes to the same node of the control flow a
  second time uses the type again that it has found there, and by then it can have begun a loop for its own variable
  (`note_unfinished_loop_again`);
- whether a switch covers all cases, while that is being found out. It counts if somebody can ask for the switch in
  another way than by the return type of the function that it is in;
- the members of a type that are being resolved. Until that is done it has none, or for a class or interface only its
  own. A property, a signature or an index signature that somebody looks for meanwhile counts if something else that is
  kept has begun since: the type of a declaration, the members of another type, an instance of a generic alias or of a
  conditional type, a part of a mapped type, a property of a union or intersection. With `type Get<X> = X["y"]` and
  `type T = { [k: string]: Get<T>; y: 1 }` the instance `Get<T>` is `1` if it is asked for first, and unknown if the
  members of `T` are. `keyof`, whether the type counts as `{}`, and every relation or inference that it takes part in
  count in any case, whatever the result is (a missing member can make a relation false, or true if it is optional).
  Only a relation to `never` does not;
- the members of a class or interface whose computed names are being bound;
- the contextual type of an argument while the call is being resolved, and the signature of a function that is called
  where it is written;
- the type predicate of a function that is being inferred; an element of a binding pattern without a type; the default
  of a type parameter; the values of an enum (each read, as all of them are computed at once);
- an intersection while it is being tested for `never` (if it turns out to be), an indexed access while it is being
  simplified, a union while it is being compared with `unknown`, a property while it is being tested as a discriminant;
- a namespace without values, or an instantiated type without members, for whose members nobody has asked: until then it
  does not count as `{}`;
- the end of a walk through base constraints after 50 of them. All types on the way are kept as types without a
  constraint;
- errors that are reported once, where something is asked for first: circular instantiations (TS5114, TS5115, TS2615),
  tuples that are too large (TS2799, TS2800), what `await` cannot take (TS1058, TS1062, TS1320 to TS1322), and the
  missing modules of `importHelpers` and of the JSX runtime (TS2354, TS2343, TS2807, TS2875);
- errors that are found while another message is written, which tsgo throws away (below).

These are not counted, for the reasons given:

- Types that are nested too deeply, for relations and for walks through base constraints. A relation is taken for true
  once three types of one declaration are nested in each other, and a walk ends after 10 constraints of one declaration.
  What was compared, or walked through, before decides where that happens. Both are met all the time. To count them
  replaced all checkers in mikro-orm and 4 to 11 of 14 in opencode-core, and none of the catalog needs it. So with types
  nested that deep `--fast` can print something else than tsgo with any file order. `TSRS_TYPE_ONLY=0` evaluates
  everything.
- Members that are read by nothing else than the resolution of the same members. A mapped type from `lib.es5.d.ts` does
  that if its type argument leads back to it. To count every read replaced 9 of 14 checkers in mikro-orm.
- The members of a type that is declared in a generic one, if only the instance that it belongs to leads to them. In
  `type Paths<T> = { [K in keyof T]: K | Paths<T[K]> }[keyof T]` nobody can ask for the members of the mapped type
  before `Paths<any>` does, which they lead back to (`is_known_only_to_its_instance`). Counted, such types replaced 3 of
  4 checkers in xstate-main (7% more CPU time than the base instead of 2% less). One gap is known: the return type of a
  generic function can lead into the instance of a conditional type without asking for that instance first. No program
  was found where that shows.
- Errors about limits (TS2589, TS2590, TS2859). Where they are reported depends on everything that was evaluated before.
  A fresh checker for each costs more than it is worth (`docs/USAGE.md`, "Side effects").
- A call that is asked for again while it is being resolved. Go resolves it a second time with the declarations around
  it hidden (`resolutionStart`), and keeps that answer. The one who asked first gets the first answer. They are equal
  unless the second one meets a circle or a contextual type that is not known yet, which count. Counted in general, it
  made opencode-core 44% slower than the base: `const P = withStatics(struct, { make: (input: Omit<P, "type">): P => ...
  })` followed by `type P = Type<typeof P>` is ordinary code there.
- A type that is found a second time while the first computation is still running. Both are equal, only built twice.
- What is read while variances are measured, and what is found for the types that they are measured with. It depends on
  when that happens in any case.
- Decorators, awaited types (not kept when circular), the depth limit of the flow analysis, and reachability.

To count too much is as expensive as to count nothing is wrong. In one version a relation to `never` counted, which
`[Self] extends [never] ? ... : ...` asks for in every class of the kind `class X extends Schema.Class<X>("X")({ ...
})`. With that, and with what is found for the types that variances are measured with, 32 checkers were replaced in
opencode-core, and it took 12 s instead of 4.4. After a change here count the replaced checkers with
`TSRS_TYPE_ONLY=log`. With 14 checkers there is one in nuxt, one to four in sentry from run to run, and none in 15 other
projects. With 4 checkers there is one in each of the two.

### The graph

- A statement is asked for as a whole, except for the bodies of functions with a written return type, into which no
  question from outside leads, and the initializers of variables with a written type, which are a node of their own:
  only the control flow of the file asks for them. A function that is called where it is written belongs to the control
  flow around it.
- A name leads to the statements that declare it as something that the place asks for (`Meaning`): `type X =
  Infer<typeof X>` next to `const X = ...` is no circle. `a.b.c` is followed through namespace imports and `export *`.
  What cannot be followed leads to every statement of the module: a missing export, `export =`, the default import of a
  CommonJS module in Node.js, JavaScript, a name that more than 64 modules pass on.
- A name in the return type or the type parameters of a function can mean a variable or a function in its body,
  `new.target` means the function, and `this` and `super` the class or object around them.
- Every statement leads to the control flow of its file outside of functions (conditions, assignments, `++` and
  `delete`, calls that can narrow, `push`), to what its import circle declares globally, and to the runtime module for
  JSX. In `object[key]` the control flow also asks for the initializer of `key`, which can be in another file.
- A declaration file is one node.

There can be many edges, so some are shared: a name with more than 16 declarations in its file has a node, and
components that lead to the same loops share the set of them.

It is made for the first question that needs it: opencode-core 28 ms, t3code-server 20, vscode and xstate-main 18, the
others under 10 (on 4 vCPUs).

To check it, a build that evaluates everything compared each question that the checker asks while it computes a type
with the edges, with all files of a program taken as one circle. In the test suites, 17 projects, 1,674 programs written
against the rules and 2,512 generated ones no question is left without an edge, except those that the build ascribes to
the wrong statement: what the check of a file asks for, and what an import or export that is merged with a declaration
means.

## Circles through an argument

An argument can make a declaration circular (TS7022, TS7023, TS7024): `function a() { return wrap(() => a()) }`, or two
functions that each call the other in an argument. tsgo reports that and gives them the type `any`. The graph finds such
a circle, whoever asks. Before there was a graph, the source text of the arguments was searched for the names of the
declarations that the call is part of, and for what imports and aliases call them. That found names too many, and no way
back through another declaration.

A call in a loop, or in a function with one, is always evaluated. The graph knows only that the statement has a loop.

JavaScript files are excluded: the properties of an object there can come from assignments anywhere in the file, which makes
cycles through arguments common.

In an import circle of more than 6,000 files each file has a graph of its own. A question from the circle is answered as
in Go there. A file outside of it can see the type that a declaration has without its circle, if that goes through two
files of the circle, where tsgo has `any`.

A call with an error can get another type: tsgo then takes the signature with the longest matching parameter list, whatever
its number of type parameters, and does not fill defaults into missing type arguments. The first version ignored that. Two
`.types` baselines changed in fast mode (`genericCombinators2`, `recursiveTypeRelations`), and a declaration with such a call
got errors at its uses that tsgo does not report. The comparison with tsgo then looked at the error baselines only. Now
the arguments are evaluated if that signature returns something else (`failed` and `passed` in
`testdata/regressions/type-only-evaluation`).

## Errors that tsgo throws away

The text of an error can need a type that is computed for it, and that can find an error, whose text needs another type.
At the third level tsgo throws the error away (`maxSerializationLevel`) but keeps the types, so nothing reports it
later. Whether that happens depends on what was computed before. While arguments were left out in the file that is being
checked, `--fast` lost such errors or had more of them than tsgo (`testdata/regressions/type-only-discarded-errors`). A
version that noted the place of an error it threw away, and dropped the results around it before it checked that file,
was wrong in other programs.

Now such an error is one of the things a checker is replaced for: the error in a file whose turn has not come is found
by a checker that has not seen the file yet. The order of the files does the rest. With one checker the 139 programs of
the review of these errors print what tsgo prints, for the same order of the files or, in 8 of them, for another one.

The opposite is not noticed. Where tsgo throws an error away because an argument, or a file later in the program, has
asked for it within two messages, `--fast` can print it (section 8 of `notes/open-history-dependence.md`). tsgo prints
it too in another order: one such program has the error with 1 or 2 checkers and not with 3 or 4. To notice it, a
checker would have to be replaced for each error in a statement that something left out leads to. With that, storybook,
which has 93 errors, took 19% longer than the base instead of 2% less (`--fast`, 4 checkers), errors under `@ts-ignore`
cost as much, and it changed none of the 139 programs.

Tried instead: a higher limit under the canonical history. With 3, 4, 8 or 16 levels, programs in one file whose errors
nest that deep print other lines than tsgo, and mostly more (9 errors became 10 to 13, 41 became 48 to 57).

## Measurements

Linux x86-64, 4 vCPUs, build without LTO, medians of 5 interleaved rounds (3 for mikro-orm, sentry and the projects
under 1 s except xstate-main, storybook and nuxt, and for vscode with 4 checkers), output byte-identical in every run.
The base is 53c59aa. Both versions against it have the other changes of December 2026 too. "As in Go" evaluates
everything in an import circle, "statement graph" is this version.

`--fast --checkers 14`, which is what `--fast` starts on a machine with 14 cores. On this one read the CPU column:

| project | base | as in Go | | | statement graph | | |
| --- | --- | --- | --- | --- | --- | --- | --- |
| | wall, CPU, peak RSS | wall | CPU | RSS | wall | CPU | RSS |
| opencode-core | 5.56 s, 21.25 s, 1590 MB | +0.2% | -3.0% | +1.6% | -30.6% | -30.5% | -20.1% |
| t3code-server | 4.31 s, 16.84 s, 1402 MB | -18.2% | -18.3% | -12.2% | -16.3% | -16.2% | -10.4% |
| mui-docs | 3.20 s, 11.94 s, 1408 MB | -23.9% | -24.5% | -17.5% | -21.9% | -22.0% | -16.5% |
| drizzle-orm | 0.73 s, 2.80 s, 463 MB | -11.0% | -11.8% | -12.4% | -11.0% | -12.2% | -12.2% |
| sentry | 5.91 s, 22.69 s, 1900 MB | -14.0% | -14.0% | -5.5% | -12.8% | -13.4% | -4.9% |
| supabase-studio | 3.42 s, 13.16 s, 1422 MB | -11.3% | -12.4% | -5.6% | -10.8% | -11.3% | -4.6% |
| cal-diy | 3.16 s, 12.22 s, 1526 MB | -6.5% | -7.4% | -5.8% | -6.7% | -7.2% | -5.3% |
| xstate-main | 0.52 s, 1.91 s, 274 MB | -7.6% | -7.7% | -3.6% | -8.9% | -7.4% | -0.7% |
| storybook | 0.74 s, 2.80 s, 416 MB | -8.9% | -6.9% | -4.4% | -8.1% | -7.2% | -4.3% |
| date-fns | 0.26 s, 0.77 s, 158 MB | -12.8% | -9.9% | -2.0% | -18.0% | -11.7% | -0.6% |
| typeorm | 0.45 s, 1.54 s, 234 MB | -8.0% | -5.3% | -2.3% | -6.8% | -2.9% | +0.8% |
| nuxt | 0.76 s, 2.79 s, 421 MB | -6.8% | -6.9% | -6.4% | -3.2% | -4.2% | -3.4% |
| mikro-orm | 3.55 s, 13.39 s, 1425 MB | -4.5% | -1.5% | -0.9% | -3.7% | -2.1% | -0.5% |
| webpack | 0.77 s, 2.95 s, 443 MB | -2.5% | -4.5% | -3.4% | -0.6% | -2.2% | -4.8% |
| vscode | 5.46 s, 21.46 s, 1859 MB | -4.6% | -5.1% | -3.2% | -4.5% | -5.3% | -2.7% |
| Compiler | 0.19 s, 0.46 s, 99 MB | -6.1% | +0.9% | +0.2% | -2.0% | +3.0% | +1.4% |
| Compiler-Unions | 0.25 s, 0.61 s, 104 MB | -6.4% | +0.7% | +2.8% | +4.4% | +3.6% | +2.2% |

`--fast` with 4 checkers:

| project | base | as in Go | | | statement graph | | |
| --- | --- | --- | --- | --- | --- | --- | --- |
| | wall, CPU, peak RSS | wall | CPU | RSS | wall | CPU | RSS |
| opencode-core | 2.31 s, 8.35 s, 767 MB | +0.1% | -2.4% | -2.7% | -13.1% | -14.3% | -11.7% |
| t3code-server | 2.63 s, 10.31 s, 938 MB | -8.8% | -9.7% | -5.9% | -4.7% | -4.7% | -4.6% |
| mui-docs | 2.02 s, 7.70 s, 978 MB | -17.3% | -18.6% | -13.6% | -13.4% | -16.4% | -12.9% |
| drizzle-orm | 0.45 s, 1.58 s, 260 MB | -6.2% | -6.1% | -3.2% | -4.8% | -7.0% | -4.8% |
| sentry | 4.56 s, 17.42 s, 1381 MB | -12.0% | -12.9% | -3.0% | -12.0% | -11.9% | -2.5% |
| supabase-studio | 2.63 s, 10.06 s, 1036 MB | -10.1% | -9.7% | -3.4% | -8.6% | -8.4% | -2.7% |
| cal-diy | 2.09 s, 7.95 s, 1006 MB | -7.1% | -6.3% | -3.5% | -5.4% | -6.5% | -3.7% |
| xstate-main | 0.37 s, 1.37 s, 196 MB | -4.7% | -4.3% | +0.4% | -3.2% | -4.7% | +1.5% |
| storybook | 0.54 s, 1.97 s, 327 MB | -2.4% | -1.1% | -0.9% | +1.4% | +2.0% | +1.3% |
| date-fns | 0.23 s, 0.67 s, 134 MB | -13.0% | -5.4% | -1.0% | -12.2% | -4.9% | +0.5% |
| typeorm | 0.40 s, 1.40 s, 192 MB | -6.4% | -5.2% | -0.2% | -4.4% | -2.0% | +2.0% |
| nuxt | 0.55 s, 2.06 s, 315 MB | -1.2% | -1.9% | -1.4% | +2.5% | +0.9% | +1.5% |
| mikro-orm | 2.81 s, 11.05 s, 1047 MB | -5.7% | -5.6% | -2.6% | -2.2% | -2.6% | -1.1% |
| webpack | 0.58 s, 2.17 s, 335 MB | -3.9% | -4.0% | -2.5% | -4.3% | -4.3% | -2.0% |
| vscode | 5.09 s, 19.86 s, 1612 MB | -4.1% | -4.4% | -1.2% | -3.7% | -4.3% | -0.1% |
| Compiler | 0.13 s, 0.36 s, 70 MB | -9.9% | -2.9% | +0.1% | -3.7% | +3.5% | +3.2% |
| Compiler-Unions | 0.18 s, 0.49 s, 74 MB | -3.4% | -0.6% | +0.7% | +7.8% | +2.8% | +3.8% |

Only opencode-core has most of its time in the arguments of a circle: 262 of its files import each other, and a few
calls in them take it (`resolve(pre)` in `plugin/internal.ts` and `Service.of({ ... })` in about 40 files). Evaluated as
in Go it lost all of the gain. Left out everywhere, which was wrong, it took 44% less wall time than the base with 14
checkers and 26% less with 4. What the graph costs of that is what leads back to itself or to a loop.

The other circles of the catalog are small (t3code-server 17 files, supabase-studio 4,495 that a router registers
globally, cal-diy 1,175) or cheap. Those projects gain nothing and pay for the graph and for the notes about what is
unfinished. Instructions against "as in Go" with `--fast --singleThreaded`: storybook +2.4%, typeorm +1.9%, mui-docs and
xstate-main +0.9%, mikro-orm +0.5%, t3code-server +0.4%, nuxt +0.3%. In default mode, which only has a few more tests
for it: between +0.1% (mikro-orm, t3code-server) and +0.6% (typeorm, webpack, mui-docs). In a program of 0.15 s the 10
ms for the graph can be seen (Compiler, Compiler-Unions).

Programs can be built that lose more. With 1,000 small files in one circle a checker is replaced 36 times when 14 are
running (0.049 s instead of 0.040). If each has a loop with two variables that are assigned from each other, and calls
with its result in other files, that is 0.122 s instead of 0.102 (4 checkers: 0.105 instead of 0.085). With a circular
constant in each file as well it takes twice the CPU time (14 checkers: 1.0 s instead of 0.5; 4: 0.33 instead of 0.24),
because a checker that has met a circle does not share its results any more. A chain of 3,000 calls in one expression
takes 45% longer (0.162 s instead of 0.112, and 0.151 as in Go).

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
- Leaving nothing out that leads to any circle or loop. That needs no fresh checkers, but costs opencode-core 11 points
  of its 28 (17% less wall time than the base, both with 14 checkers). Every class of the kind `class X extends
  Schema.Class<X>("X")({ ... })` is a circle by its name, and one `declare global { const LIBC: "gnu" | "musl" }` that
  is made from a type of the program tied 943 statements together.
- One graph of all files with code, also of those in no circle. It takes 32 to 366 ms in most of the catalog and 4.5 s
  in mui-docs. The order of the files gives the same answers.
- A graph for import circles of any size: supabase-studio +17% wall time and cal-diy +20% with 14 checkers, +22% and
  +42% with 4.
- Checking the whole program a second time when an argument that was left out meets a circle. A fresh checker checks
  only one file a second time.
- A fresh checker for each file that comes before one in whose check something unfinished was read (26 in mikro-orm, 13
  in sentry), before one with a circular declaration (more than 160 in supabase-studio), or in which a later file has
  found an error (more than 15 in webpack). The faults that these cure are as old as the work stealing (section 8 of
  `notes/open-history-dependence.md`).

## Not tried yet

In opencode-core almost every checker resolves the call `pre` in `packages/core/src/plugin/internal.ts` twice, and with
it about 10% of all types that it creates. While the call is being resolved something in it asks for the same call. The
inner resolution finishes and its answer is kept, and tsgo throws the rest of the outer one away. With the canonical
history the outer one could stop there, for calls in files that another checker checks. But it can still find errors
that tsgo prints.

## Why not in default mode

Default mode reproduces Go's order of evaluation, including the circularity errors above and the TS2589 limit, which counts
the instantiations of the arguments in the statement that first asks for the type.
