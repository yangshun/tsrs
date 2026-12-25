# perf-read-ahead: files that are certain to load join the loader's first parallel round

Goal: wall time of the parallel load on machines with few cores and in small programs, where it is a third of the run.
Base: main 53c59aae. Machine: 4 vCPUs, 16 GB, Linux x86-64, `lto = "off"` builds of both sides, four checkers.

## Where the time went

`perf record` samples per 5-10 ms window, by thread, showed the load waiting for one thread at a time:

- **Lib files arrived one level of their reference chain per round.** `lib.esnext.full` names `lib.esnext`, which names
  `lib.es2026`, and so on down to `lib.es5`: 13 rounds for date-fns, most of them a few small files. `lib.dom.d.ts` was
  parsed and bound alone for 25 ms of a 130 ms load. notes/perf-frontend-64.md measured rounds 2 to 9 at 1 ms in total
  and rejected following the lib chain. That was vscode, whose `lib` lists `DOM`, so the large lib is a root and loads
  in round 1.
- **The files of `types` waited for round 1**, because the automatic type directives were resolved in its sequential
  load.
- **A program with project references did not read ahead at all.** The reason (redirect lookups record symlink state)
  holds only when references are loaded from their sources, which the language server does and the command line does
  not.
- **The synthetic imports (`react/jsx-runtime`, `tslib`) were resolved in the sequential load**, one lookup per `.tsx`
  file on the program thread: half of sentry's sequential load.
- **A large file could start last.** TypeScript's own `checker.ts` (1.5 MB, a third of the program's load) started after
  24 ms and then ran alone for 20 ms.

## Change (filesparser.rs, fileloader.rs)

The first parallel round also follows lib references and the automatic type directives, and reads ahead in programs that
load project references from their declaration outputs, where an import of a reference's source is followed to the
output that the loader loads in its place. The prefetch resolves synthetic imports with the file's own. A round starts
its libs first, and in a round of at most 512 files those of 100 KB or more, largest first, each as a job of its own.
The rejected "largest first" of notes/perf-frontend-64.md sorted all of vscode's 9.6k files inside one `par_iter`, which
put the largest into one leaf, and paid 9.6k `stat`s.

The rounds and their sequential loads are unchanged and still decide the order of the files, include reasons and package
ids; reading ahead only finds a file parsed when its turn comes. Only files that the rounds load are read ahead: a lib
reference, a resolved `types` entry and a synthetic import that resolved are never elided. If a file is parsed as a lib
but then loaded through an import of its file name, the unused parse is released as a duplicate, so that hosts with a
reference-counted parse cache stay balanced. `tests/integration/readahead_test.rs` covers this.

## Numbers

Interleaved runs; "paired" is the median of the per-pair ratios. Instructions are of `--singleThreaded` runs (a qemu
plugin that counts every one), which do not read ahead. Peak RSS is within 0.4% except on Compiler (+1.6%, 1 MB).

| project | runs | wall base -> new | paired | instructions |
| --- | ---: | --- | ---: | ---: |
| date-fns | 21 | 0.281 -> 0.259 s | -9.5% | -0.02% |
| Compiler | 21 | 0.149 -> 0.141 s | -7.3% | -0.00% |
| supabase-studio | 7 | 3.496 -> 3.462 s | -2.3% | -0.02% |
| nuxt | 13 | 0.728 -> 0.727 s | -0.6% | -0.01% |
| sentry | 20 | 5.438 -> 5.453 s | +0.4% | -0.01% |

supabase-studio is the compiler's "Total time", the others are wall time. nuxt and sentry are unchanged within the noise
(about 1% at these run counts). Sentry's sequential load went from 95 to 45 ms, which its total does not show.

## Tried and rejected

- Holding back the imports that a round's files lead to until the round is nearly done, to keep declaration files
  together in memory: within 0.6% of the plain walk on sentry over 20 runs, so not worth its code.
- Reading ahead without following imports in programs with references: sentry -0.6% and -2.2% against the base in two
  series (16 and 20 runs; the plain walk was +0.2% and +0.4%), and date-fns keeps only a third of its gain.
- `realpath` with cached parent directories: `readlink` is 1.3% (supabase-studio) to 2.7% (nuxt) of the load's CPU,
  about 0.3% of a run. Not built.
- Sharing the merged globals between checkers: creating all four checkers takes 3 ms on date-fns and 14 ms of sentry's
  5.4 s. Not built.
