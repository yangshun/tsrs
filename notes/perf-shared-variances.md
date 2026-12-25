# perf-shared-variances: sharing the variances of generic types between `--fast` checkers (rejected)

Every checker measures the variances of the generics that its files relate, and with many checkers most of that work is
done again and again. With `--fast --checkers 14` (d3749ce, 4-core VM), measurements take 66% of drizzle-orm's CPU, 28% of
mui-docs', 25% of mikro-orm's and 20% of cal-diy's. Sharing them saved up to 44% of the wall time, but changed what
ordinary programs print. The rule that would be safe saves nothing.

## What was built

A checker took the variances that another one had measured, or waited for them. A value can be shared only if every
checker would get the same one, and in Go it depends on what the checker did before. So each outermost measurement got its own
marker types and empty relation caches, instantiations with a marker type did not count for `isDeeplyNestedType`, and
circles of generics were measured in a fixed order.

Medians of 10 pairs against 66b3c56, output of all projects unchanged:

| project | 14 checkers: wall, CPU, peak RSS | 4 checkers: wall, CPU, peak RSS |
| --- | --- | --- |
| drizzle-orm | -44%, -45%, -42% | -20%, -18%, -16% |
| mui-docs | -20%, -21%, -18% | -8%, -11%, -10% |
| cal-diy | -10%, -10%, -10% | -4%, -4%, -3% |
| mikro-orm | -7%, -7%, -7% | |

173,334 comparisons of a shared value with one measured the same way found no difference either. They compared the new
measurement with itself, not with Go.

## Why it is wrong

Small programs, with tsgo printing the same at 1, 2, 4 and 8 checkers, and `--fast` without the change too. About 0.5% of
6,400 random modules with generics differed. `make` is `declare function make<T>(): T`.

- `interface Schema<T> { partial(): Schema<Partial<T>>; parse(x: unknown): T }` and
  `interface Field<T> { schema: Schema<T>; owner: T extends { schema: Schema<T> } ? T : null }`:
  `const a: Field<string> = make<Field<"a">>()` is a false error. tsgo measures `Field` as Unreliable, from the relation cache
  entries that measuring `Schema` leaves, and then compares the members.
- `interface Form<T> { value: T; required(): Form<Required<T>> }` and
  `interface Store<T> { inner: T extends Form<infer U> ? U : null; use(form: Form<T>): void }`:
  the error in `const a: Store<string> = make<Store<any>>()` is lost.
- `interface Node<T> { kind: T extends Node<T[]> ? "list" : "leaf" }` and `interface Tag<T> { kind: Node<T>["kind"] }`:
  another type is inferred for the `T` of `both<T>(a: Tag<T>, b: Tag<T>)`.
- `interface Calendar<T> { years: Map<number, { months: Map<number, { days: Map<number, T> }> }> }`: tsgo stops at the third
  `Map` and finds `T` independent; the new measurement did not.
- `type Inner<T> = T extends object ? { inner: T extends Model<T> ? Model<T> : T } : never` with
  `interface Model<T> { init(x: Required<T>): void; inner: Inner<T> }` overflows the stack, and a program of four such generics
  does not end: without the relation cache of the enclosing measurement, a pair is compared again and again.
- N small generics around one large generic that is Unmeasurable cost N times its members, because each has its own marker
  types: 40 times the CPU for 1,000 around one of 1,000 members, and a false TS2589.

Two faults of the sharing itself could have been repaired: a checker that waited took the final value of a generic inside
its own measurement of the same circle, and a circle entered by its first symbol was not checked. One could not: a checker
that takes a value does not make the types that measuring makes. `interface Config<T> { value: T; users: User[] }` interns
`User[]` from a type node, which `isDeeplyNestedType` leaves out of its count. Without that, `first<T>(page: Page<T>): T` infers
`unknown` from `rows: { items: User[] }[]`.

## What a safe rule would save

Checkers measure as Go does and publish only what cannot depend on their history. A trace of all outermost measurements
and what they read (d3749ce, 14 checkers, 2 or 3 runs), replayed per checker:

| share of the CPU of the process | drizzle-orm | mui-docs | cal-diy | mikro-orm |
| --- | ---: | ---: | ---: | ---: |
| saved by a safe rule | 0.2-0.3% | 0.1% | 2-3% | 0.1% |
| saved if any finished value is taken by a checker that knows none of the generics in it | 1.3-3.8% | 1.7-2.1% | 11-12% | 6-7% |
| the same, also if it knows some of them, and waiting | 29-30% | 17-18% | 14-15% | 19-20% |

The large measurements are never independent of the history: 90 to 98% of the measuring CPU is in measurements that read a
relation of marker types from an earlier one, and 89 to 98% in measurements that some history could have cut in
`isDeeplyNestedType`.

Before another attempt: compare random modules with Go first, with one checker and the new measurement in every checker. That
finds the faults above in minutes.
