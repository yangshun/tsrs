// --fast creates the members of `Pick`-like and `Partial`-like types as they are asked for, and answers from the mapped
// type whether all of them are optional (a weak type, TS2559) and which names they have.
interface Wide {
  a: string;
  b: number;
  c?: boolean;
  readonly d: "d";
  e: 1;
  f: 2;
  g: 3;
  h: 4;
  i: 5;
  "0": 6;
}
type Keys = "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h" | "0";
type Some = Pick<Wide, Keys>;
declare const some: Some;
export const a1: number = some.a;
export const c1: boolean = some.c;
some.d = "d";
export const zero: string = some["0"];
export const missing = some.i;
export const name: string = some.toString;
export const full: Some = { a: "", b: 1, d: "d", e: 1, f: 2, g: 3, h: 4 };
export const extra: Some = { a: "", b: 1, d: "d", e: 1, f: 2, g: 3, h: 4, "0": 6, z: 1 };

// The names of a Record come from its keys only.
type Table = Record<"k0" | "k1" | "k2" | "k3" | "k4" | "k5" | "k6" | "k7", { v: number }>;
declare const table: Table;
export const k0: string = table.k0;
export const k9 = table.k9;

// Weak types: nothing in common is an error, unless a member is required or there is an index signature.
declare const other: { zzz: number };
export const weak1: Partial<Wide> = other;
export const weak2: Partial<Wide & { more: 1 }> = other;
export const weak3: Partial<Some> = other;
export const weak4: Pick<Wide, Keys> = other;
interface Loose {
  a?: 1;
  b?: 1;
  c?: 1;
  d?: 1;
  e?: 1;
  f?: 1;
  g?: 1;
  h?: 1;
}
type LooseKeys = keyof Loose;
export const weak5: Pick<Loose, LooseKeys> = other;
export const strict5: Required<Loose> = other;
export const indexed: Partial<Loose & { [key: string]: unknown }> = other;
export const empty: Partial<{}> = other;

// Two mapped constituents share a name whose types exclude each other: the intersection is never.
type Left = Pick<{ kind: "l"; b: 1; c: 1; d: 1; e: 1; f: 1; g: 1; h: 1 }, "kind" | "b" | "c" | "d" | "e" | "f" | "g" | "h">;
type Right = Pick<{ kind: "r"; p: 1; q: 1; r: 1; s: 1; t: 1; u: 1; v: 1 }, "kind" | "p" | "q" | "r" | "s" | "t" | "u" | "v">;
declare const both: Left & Right;
export const never1: 0 = both;
export const never2 = both.b;
declare const fine: Omit<Left, "kind"> & Right;
export const fine1: 0 = fine.b;
export const fine2: 0 = fine.kind;

// A recursive one.
type Deep<T> = { [K in keyof T]?: Deep<T[K]> };
interface Node1 {
  next: Node1;
  value: string;
}
declare const deep: Deep<Node1>;
export const deep1: number = deep.next?.next?.value;
export const deep2: Deep<Node1> = { next: { next: { value: 1 } } };
