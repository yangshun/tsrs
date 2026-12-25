// The contextual type of a property is looked up in every constituent of a contextual union, and literals of one type
// ask for the same names again. Two unions, two names, a computed name and a symbol must not be mixed up.
type A = { f: (x: number) => void; g?: (x: "ga") => void } | { h: 1; f: (x: string) => void; [k: string]: unknown };
type B = { f: (x: bigint) => void; g: (x: "gb") => void } | { f: (x: boolean) => void; h: 2 };
declare const any: any;
const a: A[] = [{ f: x => x.a1 }, { f: x => x.a2, g: x => x.a3 }, { f: x => x.a4, h: 1 }, { g: x => x.a5, f: x => x.a6 }, any];
const b: B[] = [{ f: x => x.b1, g: x => x.b2 }, { f: x => x.b3, h: 2 }, { f: x => x.b4, g: x => x.b5 }, { f: x => x.b6, h: 2 }];
const key = "f", sym = Symbol();
type C = { [sym]: (x: number) => void; f: (x: string) => void } | { [sym]: (x: string) => void; f: (x: string) => void };
const c: C[] = [{ [sym]: x => x.c1, [key]: x => x.c2 }, { [sym]: x => x.c3, f: x => x.c4 }, { [key]: x => x.c5, [sym]: x => x.c6 }];
// Each instantiation has its own union.
type G<T> = { v: T; f: (x: T) => void } | { w: T; f: (x: T) => void };
declare function gen<T>(t: T, g: G<T>): void;
gen(1, { v: 1, f: x => x.g1 }); gen("", { v: "", f: x => x.g2 }); gen(1, { w: 1, f: x => x.g3 }); gen("", { w: "", f: x => x.g4 });
// The contextual type of a literal follows from the property that is asked for.
type E = { mode: "p" | "q"; at: [1, 2] } | { mode: "r"; at: [3] };
const e: E[] = [{ mode: "x", at: [1, 2] }, { mode: "r", at: [4] }, { at: [1, 3], mode: "p" }, { mode: "r", at: [3] }, { mode: "q", at: [3] }];
export {};
