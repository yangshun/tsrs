// Getting the members of the second constituent of `Both` asks for `Both["a"]`. tsgo does that while it makes the property
// `a` of `Both`, and the property that it makes last is the one that stays. tsrs listed the constituents first and kept the
// property that the inner question had made, of the first constituent alone: a false TS2430 here.
interface Sub extends Both { b: 1 }
interface A { a: 1; [k: number]: 1 }
type Both = { [K in keyof A]: K } & { [K in keyof A]: K extends "a" ? { c: 1 } : Both["a"] };
declare const sub: Sub;
export const shown: null = sub.a;
