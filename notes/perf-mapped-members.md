# perf-mapped-members: members of mapped types

Question: which work of `resolveMappedTypeMembers` can go without changing the types that are created or their order,
and what more can `--fast` leave out?

## Who asks, and what is read

Site counts, one checker, on 53c59aa:

| | mikro-orm | mui-docs | supabase-studio |
| --- | ---: | ---: | ---: |
| mapped members created | 816,676 | 620,480 | 307,224 |
| ... looked up by name | 63% | 40% | 68% |
| ... with their type read | 30% | 22% | 62% |
| combined properties created by `somePropertyReducesToNever` | 515,802 | 450,740 | 66,084 |
| ... optional in every constituent, so never a never-reduced property | 15% | 97% | 11% |

## What landed

- Members of `{ [P in keyof T]: X }` are made from the property of `T` at hand (no second lookup), with one hash of the
  name, no search for a name that is known to be new and, for a `T` with a sorted property list, no sort.
  `MappedSymbolLinks` are only stored for members whose key type is not their name type or that have no origin:
  `get_origin_of_mapped_symbol` finds the origin of the others again.
- With lazy members (`--fast`), a property that is optional in every constituent of an intersection rules out `never`
  without its types.

Instructions with one checker (Linux x86-64, exact counts), against 66b3c56:

| project | members, default | members, `--fast` | both, `--fast` |
| --- | ---: | ---: | ---: |
| mui-docs | -0.82% | -0.65% | -3.74% |
| mikro-orm | -0.54% | -0.62% | -0.69% |
| cal-diy | -0.51% | -0.48% | -0.63% |
| supabase-studio | -0.42% | -0.42% | -0.45% |
| xstate-main | -0.37% | -0.31% | -0.32% |

Peak RSS (median of 5 interleaved runs), against 66b3c56:

| project | members, one checker | members, default | both, `--fast` |
| --- | ---: | ---: | ---: |
| mui-docs | -2.0% | -2.8% | -2.9% |
| mikro-orm | -1.6% | -1.8% | -1.6% |
| cal-diy | -1.2% | -1.1% | -1.3% |
| supabase-studio | -1.0% | -1.1% | -1.7% |
| xstate-main | -0.7% | +0.2% | -1.2% |

## What these must keep

- `setStructuredTypeMembers` marks the type resolved before it lists the named members: listing resolves aliases, which
  can ask for the same members (upstream's `noFlakyDiagnosticsExportStar*` tests).
- The properties of a type with a member layout are not sorted (declared members, then inherited ones), so its order is
  not reused.

## Measured and rejected

- In default mode, testing for never without creating the property when a type is not known yet (do the type work, skip
  the symbol): +0.44% on mui-docs and +0.55% on drizzle-orm. These properties are mostly asked for again.
- Listing only shared names for intersections with a union constituent: there are none on mui-docs (intersections are
  distributed); its remaining listing time is of unions.
