# perf-call-resolution: contextual types and arguments that are asked for again (2026-12-25)

Checking a call visits its arguments several times (inference, applicability, the body pass), and every member of a
literal asks two to four times for its contextual type. This round kept the answers that a repeat would only find again.
Exact in both modes: an answer is kept only if computing it created no type, instantiated nothing, reported nothing and
read no state in progress, so types, type ids and the TS2589 count stay tsgo's.

- `contextualmemo.rs`: the entry that a literal pushes on the contextual type stack keeps the literal's apparent contextual
  type, the contextual type of the member asked about last and whether the literal is in a const context. A table of 256
  slots keeps the answers asked for with no literal around (the deferred checks).
- `expressionmemo.rs`: 1,024 slots with the type of identifiers, for passes that check them again. Not kept where the type
  came from the context.
- `members_that_can_discriminate` (`relater_1.rs`): discriminating a contextual union asked for every optional
  discriminant that a literal or JSX element lacks whether each constituent accepts `undefined`. If all agree, the member
  cannot narrow the union, whatever the literal is; each union remembers the members that can matter.

Fixtures: `contextual-type-memo`, `expression-memo-passes`, `contextual-union-missing-discriminant`.

Linux x86-64, builds without LTO and PGO, exact instruction counts with one checker, base 53c59aae; output identical:

| project | default | `--fast` | wall, 1 checker, default |
| --- | ---: | ---: | ---: |
| sentry | -15.9% | -14.4% | -17.6% |
| xstate-main | -5.3% | -4.0% | -3.3% |
| mui-docs | -4.3% | -2.5% | -4.3% |
| vscode | -3.7% | -2.7% | -2.2% |
| webpack | -2.6% | -1.6% | |

Peak RSS within 0.6%.

Rejected:

- Storing the type of every kind of expression (literals and functions get another type in another context, and the rest is
  cheap; see also notes/perf-app-code.md).
- Storing the type of property accesses. The first version did, and made a program with an unusual circle print other errors:
  checking `a` in `a.b` a second time can walk the flow graph for the initializer of a declaration, which the memo left out.
  So an evaluation that checks another expression is not kept. A version that keeps `a.b.c` only if its objects could be
  kept too (with a shadow mode that evaluates every hit again) saved 0.6% of the instructions on vscode, 0.1% on webpack and
  sentry and nothing on xstate-main and mui-docs, in default mode.
