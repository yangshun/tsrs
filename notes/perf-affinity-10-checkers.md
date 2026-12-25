# perf-affinity-10-checkers: module affinity from 10 checkers on

Question: how even is the check pass of `--fast` with 14 checkers, the default on 14 cores, and what would shorten its
busiest checker?

Answer: the pass is close to even on most projects, and what is left is repeated cold work, not stealing. Applying the
module affinity and its sticky thieves (notes/perf-clustered-assignment.md) from 10 checkers on, instead of 16, lowers
the CPU of the check pass by 2.6% and its busiest checker by 3.4%, averaged over eight projects and four checker counts.

Base: 90f9438. Machine: 4 vCPUs, 16 GB, Linux x86-64, a noisy VM. No machine with 10 or more cores was available, so the
wall time below mostly shows the CPU saved. The effect on 10 to 14 real cores is an estimate.

## How even the pass is

With 14 threads on 4 cores the threads do not advance at the same pace, and a thread that gets more CPU steals more, so
the raw busiest checker overstates the imbalance. The numbers replay each recorded run (`TSRS_FILE_TIMES`) on 14 equal
cores with the pool's stealing rules and the measured CPU of each file. Thread CPU, ms, medians of three runs on the
base; the bound is the larger of the average checker and the largest file.

| project | average | busiest | busiest / average | bound |
| --- | ---: | ---: | ---: | ---: |
| mui-docs | 1043 | 1370 | 1.45 | 1043 |
| mikro-orm | 1222 | 1500 | 1.27 | 1222 |
| next-packages-next | 314 | 357 | 1.16 | 357 |
| webpack | 203 | 229 | 1.11 | 203 |
| supabase-studio | 956 | 1039 | 1.09 | 956 |
| cal-diy | 908 | 999 | 1.08 | 908 |
| t3code-server | 1198 | 1284 | 1.06 | 1198 |
| vscode | 1634 | 1637 | 1.00 | 1634 |

Where there is a gap, the tail is a file of light static weight and high cost that starts late (mikro-orm
`target-key-edge-cases.sqlite.test.ts`, mui-docs `ThemeNestingExtend.tsx`).

The larger cost is cold work. From 1 to 14 checkers the CPU of the pass grows by 26% (vscode) to 70% (mui-docs) of an
average checker per added checker (one run each, and an upper estimate: 14 threads also share the caches of 4 cores).
The dearest files are mostly dear only when cold: mui-docs `Locales.tsx` takes 745 ms at 14 checkers and 2 ms at 1.

## What is different from the rejection

The gate at 16 came from measurements at 4 and 8 checkers. The counts between were not measured. The limit on thieves
per queue (notes/perf-icount-assign.md) keeps its range of 8 to 15 checkers, so both now apply from 10 to 15.

## Numbers

Affinity on against off in one binary, alternating pairs. CPU of the check pass and replayed busiest checker, as the
mean log ratio per checker count (10, 12 and 13: 4 pairs; 14: 6, and 14 pairs for the three projects marked *). A count
is a placement of its own, and one placement can win or lose 10% by luck, so the last column of each half, the mean of
the four counts with its standard error, is the result.

| project | CPU: 10 | 12 | 13 | 14 | mean | busiest: 10 | 12 | 13 | 14 | mean |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mui-docs | -12.1% | +4.5% | -9.7% | -7.1% | -6.3 ± 3.8% | -14.7% | -10.4% | -4.1% | -12.5% | -10.5 ± 2.5% |
| next-packages-next* | -3.8% | -13.1% | +7.6% | -5.3% | -3.9 ± 4.4% | -12.5% | -8.1% | +15.7% | -12.3% | -4.9 ± 6.7% |
| mikro-orm | +5.4% | -11.2% | -4.3% | +2.2% | -2.2 ± 3.8% | +5.1% | -14.1% | +5.2% | -11.9% | -4.3 ± 5.5% |
| vscode | -0.6% | -5.2% | -3.9% | -3.9% | -3.4 ± 1.0% | -0.4% | -5.2% | -3.7% | -1.7% | -2.8 ± 1.1% |
| supabase-studio | -3.1% | +1.1% | -7.0% | -4.0% | -3.3 ± 1.7% | -6.0% | +1.6% | -3.2% | -0.8% | -2.1 ± 1.7% |
| webpack | +3.5% | +1.5% | +6.6% | -10.2% | +0.1 ± 3.8% | +8.6% | -4.9% | +4.5% | -12.3% | -1.4 ± 4.8% |
| t3code-server* | +5.3% | -11.0% | +4.6% | -7.1% | -2.3 ± 4.2% | +5.8% | -8.1% | +5.2% | -3.0% | -0.2 ± 3.4% |
| cal-diy* | -2.5% | +6.0% | -1.5% | +1.3% | +0.8 ± 1.9% | -2.4% | +7.8% | -8.6% | +3.1% | -0.2 ± 3.6% |
| all | | | | | -2.6 ± 0.8% | | | | | -3.4 ± 1.3% |

The whole process, 10 pairs at 14 checkers and 6 at 10: wall time as the median of the paired ratios, CPU (user + system)
and peak RSS as ratios of medians.

| project | wall, 14 | CPU, 14 | peak, 14 | wall, 10 | CPU, 10 | peak, 10 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| mui-docs | -6.2% | -6.2% | -4.6% | -0.9% | -2.4% | -2.1% |
| t3code-server | -6.0% | -5.5% | -4.7% | -4.6% | -4.1% | -2.7% |
| next-packages-next | -2.3% | -1.6% | -0.1% | +0.3% | -0.5% | -0.2% |
| supabase-studio | -2.0% | -2.4% | -1.7% | -1.6% | -1.9% | -1.6% |
| cal-diy | -1.4% | -0.7% | -0.7% | -0.3% | 0.0% | -0.8% |
| mikro-orm | -1.4% | +0.9% | +1.0% | -1.0% | +0.5% | -0.1% |
| webpack | +0.1% | -0.5% | -1.1% | -1.3% | -1.4% | -1.4% |
| vscode | +0.3% | -0.7% | -2.3% | -1.8% | -2.0% | -2.4% |

Instructions of the whole process at 14 checkers (a qemu plugin that counts every one; one run per cell, a repeat of the
base on t3code-server gave 99.9 G):

| project | base | new | change |
| --- | ---: | ---: | ---: |
| t3code-server | 101.8 G | 94.5 G | -7.1% |
| mui-docs | 102.3 G | 95.9 G | -6.2% |
| vscode | 121.1 G | 119.1 G | -1.7% |

The output and exit code were the same in every run. With fewer than 10 checkers, in the default mode and with
`--singleThreaded` nothing changes.

## Not done

- 9 and 11 checkers were not measured.
- Without the sticky thieves (14 checkers, 6 pairs) the busiest checker was no better on any project beyond the noise.
- The files that are dear on a warm checker too (mikro-orm `target-key-edge-cases.sqlite.test.ts` 441 ms,
  `GH6655.test.ts` 312 ms, mui-docs `renderCountry.js` 248 ms) spend it in type argument inference with a flat profile.
