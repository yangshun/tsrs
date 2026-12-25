# perf-bare-name-resolutions: one resolution of a package per scope, not per importing directory

Goal: module resolution, a quarter to a third of the front end's CPU (sentry 28%, supabase-studio 24%). Base: the commit
before (read ahead, notes/perf-read-ahead.md). Machine: 4 vCPUs, Linux x86-64.

## Where the time went

The resolution cache is keyed by containing directory, name, mode and redirect, as in Go. A large app imports the same
few packages and `paths` names from every directory (sentry: `react`, `sentry/utils/...`), and each directory resolved
them again: the ancestor walk, the package.json lookups, `exports`, the file probes and the real path.
`load_module_from_nearest_node_modules_directory` alone was 9 to 13% of the front end. The system calls were cached
already; what repeated was the path building, hashing and lock traffic around them.

## Change (tsrs_module resolver.rs)

After the per-directory caches miss, a bare name is looked up by what its resolution reads of the directory
(`bare_name_scope`):

- the nearest ancestor that has a `node_modules` directory. The walk skips the ones without, so directories with the
  same nearest one walk the same list from there;
- the package scope (nearest package.json), which a package's import of itself reads;
- whether the directory is inside `node_modules`, which that import also asks with `allowJs`.

`paths`, `typeRoots` and the package's own files do not depend on the directory. Not used for relative and rooted names,
`#` imports, traced resolutions, or with a typings location (the language server's automatic typings), which read more.
A resolution with diagnostics is not kept.

The scope of a directory is computed once. Its probes include those that a resolution makes of the directory's
ancestors, so a host that records probes for a watcher still sees them for every directory. The per-directory cache is
filled as before.

`testdata/regressions/bare-name-resolution-scopes` has a pair of directories that differ in each part of the key alone;
its expected output is the Go compiler's. Leaving any one of the three parts out of the key makes it fail.

## Numbers

Instructions: `--singleThreaded`, counted exactly (qemu plugin). Wall time: default checkers, interleaved, median of the
per-pair ratios.

| project | instructions base -> new | change | wall, read ahead alone | wall, with this change | runs | peak RSS |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| sentry | 83.337 -> 81.984 G | -1.62% | +1.2% | -2.0% | 13 | -0.4% |
| date-fns | 3.544 -> 3.506 G | -1.10% | -8.1% | -11.6% | 21 | +0.1% |
| supabase-studio | 43.115 -> 42.651 G | -1.07% | -0.1% | -1.7% | 13 | -0.3% |
| nuxt | 8.891 -> 8.860 G | -0.35% | -4.5% | -3.9% | 9 | -0.1% |
| Compiler | 1.801 -> 1.801 G | 0.00% | | | | |

Wall changes are against main 53c59aae. Front-end CPU against main: sentry -7.5%, supabase-studio -4.9%, date-fns -5.2%.
nuxt gains little because pnpm gives nearly every package a nearest `node_modules` of its own.
