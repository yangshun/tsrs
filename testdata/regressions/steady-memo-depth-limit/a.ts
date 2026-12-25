// `keyof Renamed<Item>` nests several instantiations. After the shallow uses it is steady; the deepest use must still
// run into the limit of 100 nested instantiations.
interface Item {
  a: 1;
  b: 2;
}
type Renamed<T> = {
  [K in keyof T as Uppercase<Lowercase<Uppercase<Lowercase<Uppercase<Lowercase<`x_${K & string}`>>>>>>]: T[K];
};
// N only keeps the uses apart in the cache of the conditional type.
type Down<T, D extends 1[], N> = D extends [1, ...infer R extends 1[]] ? Down<T, R, N> | 0 : keyof Renamed<T> | N;
export const s0: Down<Item, [], 1> = "none";
export const s1: Down<Item, [], 2> = "none";
export const s2: Down<Item, [], 3> = "none";
export const s3: Down<Item, [], 4> = "none";
export const deep: Down<Item, [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1], 5> = "none";
