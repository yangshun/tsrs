# `React.ElementType<P>` in every checker: three shortcuts that do not pay

`ElementType<P>` tests `P` against the props of 176 elements (`{ [K in Tag]: P extends JSX.IntrinsicElements[K] ? K :
never }[Tag]`). MUI writes it in the props of nearly every component (`TransitionProps`, `InputBaseComponentProps`,
`InputLabelProps`, ...), so on mui-docs it is the conditional type that costs the most CPU when checkers repeat work:

| mui-docs, `--fast` | evaluations | thread CPU |
| --- | --- | --- |
| 1 checker | 25 | 91-95 ms |
| 14 checkers (4 cores) | about 127 | 0.92-1.03 s of about 11 s |

cal-diy never evaluates it, supabase-studio only `ElementType<any>` (1 ms). Most evaluations take 2-14 ms with one
checker, and there is no single step in it to save: a third is the event handlers comparing the elements events come from
(`HTMLElement` with `HTMLAnchorElement`, in both directions), the rest is spread over the 280-320 props of each target.

## Measured and rejected

All in `--fast`. Instructions are on 09726b8, `ElementType` CPU on 09726b8 with the conditional prefilter and the lazy
`Pick` members (two runs each). The first two did not change the output of the five projects; the third was timed only.

| shortcut | `ElementType` CPU, 14 checkers | instructions, 1 checker |
| --- | --- | --- |
| Try the property the last comparison with the same declaration failed at first (`onCopy`, after 318 others) | with the next row: 0.98 -> 0.81 s | mui-docs -0.5%; cal-diy, supabase-studio, xstate-main, mikro-orm +0.1 to +0.2% |
| See from the declarations of two interfaces that a required property is missing, without their member tables | see above | mui-docs 0.0%, others up to +0.1% |
| Relate a base interface both sides inherit from (`HTMLAttributes<T>`) once, by its variances, and skip the members inherited from it | on top of the first two: 0.79-0.84 -> 0.85-1.08 s | not counted; `ElementType` 75-77 -> 82-83 ms |

- The first two together save about 0.17 s in `ElementType` on mui-docs, but total CPU at 14 checkers changed by -0.5%
  and wall by -1.7% in one series of six runs, where either alone read +0.7% CPU: noise. The second saves 7 of 27 ms in
  a file with one `ElementType` and nothing in the project, which resolves the elements' members anyway.
- The third applies (the variances of `HTMLAttributes` and `DOMAttributes` are bivariant and reliable), but where the
  type arguments are not related the comparison still runs, and finding the shared bases costs as much as it saves.
- A probe with a clock read for every property put the first shortcut at 6% of the CPU. The clock was most of that:
  time whole evaluations, not properties.

## What would pay

Not repeating the evaluations: 25 distinct ones become about 127. Their results are unions of tag names and
`ComponentType<P>`, made of declared types, and depend only on the alias and its arguments, so a store shared between
checkers could describe them. That bounds the gain at about 0.85 s of the 11 s of CPU, before the cost of importing.
