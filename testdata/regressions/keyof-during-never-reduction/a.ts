// While tsgo finds out that I is never, it looks at the type of each property that both constituents have, and those
// types can ask for I again: I is an ordinary intersection for them. An answer found then must not be kept for later.
declare const i: I;
export const s: string = i;
interface A { n: "x"; p: [keyof M, keyof M]; kind: "a" }
interface B { n: string; p: object; kind: "b" }
type I = A & B; // never, because of `kind`
type M = { [K in "n" as I[K]]: 1 };

declare const k: keyof M;
export const nothing: 0 = k;
