// A call's contextual type is inferred to the signature's return type twice: into the call's inference context and into
// the one that becomes the return mapper. The second walk passes over the visits of the first that had no effect
// (crates/tsrs_checker/src/inferrepeat.rs). Here both types hold a union of closely matching endpoints, so most visits
// have none, and the visits that infer to `T` and `U` are among them. Without the second walk's candidates the
// literals below would widen, and the calls marked ok would report errors.
interface Endpoint<Name extends string, In, Out> {
  readonly name: Name;
  readonly input: In;
  readonly output: Out;
  map<Out2>(f: (out: Out) => Out2): Endpoint<Name, In, Out2>;
  prefix<P extends string>(p: P): Endpoint<`${P}${Name}`, In, Out>;
}
interface Api<Endpoints> {
  readonly endpoints: Endpoints;
  add<E>(endpoint: E): Api<Endpoints | E>;
  handle<R>(f: (endpoint: Endpoints) => R): R;
}
type Fixed =
  | Endpoint<'e0', { id0: string; page: { size: number } }, { ok0: boolean; items: { v: number }[] }>
  | Endpoint<'e1', { id1: string; page: { size: number } }, { ok1: boolean; items: { v: number }[] }>
  | Endpoint<'e2', { id2: string; page: { size: number } }, { ok2: boolean; items: { v: number }[] }>
  | Endpoint<'e3', { id3: string; page: { size: number } }, { ok3: boolean; items: { v: number }[] }>
  | Endpoint<'e4', { id4: string; page: { size: number } }, { ok4: boolean; items: { v: number }[] }>
  | Endpoint<'e5', { id5: string; page: { size: number } }, { ok5: boolean; items: { v: number }[] }>
  | Endpoint<'e6', { id6: string; page: { size: number } }, { ok6: boolean; items: { v: number }[] }>
  | Endpoint<'e7', { id7: string; page: { size: number } }, { ok7: boolean; items: { v: number }[] }>
  | Endpoint<'e8', { id8: string; page: { size: number } }, { ok8: boolean; items: { v: number }[] }>
  | Endpoint<'e9', { id9: string; page: { size: number } }, { ok9: boolean; items: { v: number }[] }>
  | Endpoint<'e10', { id10: string; page: { size: number } }, { ok10: boolean; items: { v: number }[] }>
  | Endpoint<'e11', { id11: string; page: { size: number } }, { ok11: boolean; items: { v: number }[] }>;
declare function withItems<T>(items: T[]): Api<Fixed | Endpoint<'items', { page: { size: number } }, { items: T[] }>>;
declare function withBoth<T, U>(items: T[], visit: (item: T) => U): Api<
  Fixed | Endpoint<'items', { page: { size: number } }, { items: T[] }> | Endpoint<'visited', { from: T }, { last: U }>
>;
type Item = { kind: 'a' | 'b'; mode: 1 | 2 };
type Items<T> = Api<Fixed | Endpoint<'items', { page: { size: number } }, { items: T[] }>>;
type Both<T, U> = Api<
  Fixed | Endpoint<'items', { page: { size: number } }, { items: T[] }> | Endpoint<'visited', { from: T }, { last: U }>
>;

export const ok1: Items<Item> = withItems([{ kind: 'a', mode: 1 }]);
export const ok2: Items<Item> = withItems([{ kind: 'b', mode: 2 }, { kind: 'a', mode: 1 }]);
export const ok3: Both<Item, { tag: 'x' | 'y' }> = withBoth([{ kind: 'a', mode: 2 }], item => ({ tag: item.mode > 1 ? 'x' : 'y' }));
export const ok4: Both<Item, Item> = withBoth([{ kind: 'b', mode: 1 }], () => ({ kind: 'a', mode: 2 }));
export function nested(): Items<Item> {
  return withItems([...[{ kind: 'a' as const, mode: 1 as const }], { kind: 'b', mode: 2 }]);
}

export const bad1: Items<Item> = withItems([{ kind: 'c', mode: 1 }]);
// Another contextual type for the same signature: the visits of one call are not used for the next.
export const bad2: Items<{ kind: 'only'; mode: 1 }> = withItems([{ kind: 'a', mode: 1 }]);
export const ok5: Items<{ kind: 'only'; mode: 1 }> = withItems([{ kind: 'only', mode: 1 }]);
