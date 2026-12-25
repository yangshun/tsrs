// The same union built again from the same inputs must give the same type and report the same errors as the first time
// (unioncache.rs), and an indexed access through a union index likewise (`TSRS_IA_MEMO`). Every target is `0`, so that
// the type is printed.
declare const c: boolean;
declare const n: number;
declare class Base { b: number; }
declare class Derived extends Base { d: string; }
declare const base: Base, derived: Derived;
type Digit = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9;
type Named = "a" | "b";
type Other = "c" | "d";
type Box<T> = { v: T } | undefined;

// Subtype reduction, literal reduction, widening, input order and `any`, `unknown`, `never`.
export const r1: 0 = c ? base : derived, r2: 0 = c ? base : derived, r3: 0 = c ? derived : base;
export const a1: 0 = [1, "s", 1], a2: 0 = [1, "s", 1], a3: 0 = ["s", 1];
export const w1: 0 = c ? "x" : n, w2: 0 = c ? "x" : n, w3: 0 = c ? "x" : "x";
export const o1: 0 = c ? { p: 1 } : { q: 2 }, o2: 0 = c ? { p: 1 } : { q: 2 };
declare function either<A, B>(a: A, b: B): A | B;
export const e1: 0 = either(1 as any, "s"), e2: 0 = either(1 as unknown, "s"), e3: 0 = either(1 as never, "s");
export const e4: 0 = either(1 as any, "s"), e5: 0 = either(1 as unknown, "s"), e6: 0 = either(1 as never, "s");
export const e7: 0 = either(base, derived), e8: 0 = either(base, derived), e9: 0 = either(derived, base);

// Unions of named unions keep an origin, and an alias belongs to the first union that has it.
type Both = Named | Other;
export declare const b1: Named | Other, b2: Named | Other, b3: Both, b4: Other | Named, b5: "a" | "b" | "c" | "d";
export const n1: 0 = b1, n2: 0 = b2, n3: 0 = b3, n4: 0 = b4, n5: 0 = b5;
export declare const x1: Box<string>, x2: Box<string>, x3: { v: string } | undefined, x4: Box<number>;
export const y1: 0 = x1, y2: 0 = x2, y3: 0 = x3, y4: 0 = x4;

// Template literals absorb the strings they match, each time.
export declare const t1: `a${string}` | "ab" | "b", t2: `a${string}` | "ab" | "b", t3: "ab" | "b" | `${number}` | "1";
export const u1: 0 = t1, u2: 0 = t2, u3: 0 = t3;

// More than eight inputs: the table for long keys.
export const l1: 0 = [1, "a", true, null, undefined, 1n, base, { l: 1 }, [2], () => 1];
export const l2: 0 = [1, "a", true, null, undefined, 1n, base, { l: 1 }, [2], () => 1];

// Constrained type variables.
export function generic<T extends string | undefined, K extends keyof Shape>(t: T, s: Shape, k: K) {
  const g1: 0 = c ? t : null, g2: 0 = c ? t : null;
  if (t) { const g3: 0 = c ? t : null, g4: 0 = c ? t : null; }
  const g5: 0 = c ? s[k] : 1, g6: 0 = c ? s[k] : 1;
}

// A union index.
interface Shape { a: string; b: number; c: Shape["a" | "b"]; d?: boolean }
export declare const i1: Shape[Named], i2: Shape[Named], i3: Shape["a" | "z"], i4: Shape["a" | "z"];
export declare const i5: Shape[keyof Shape], i6: Shape[keyof Shape], i7: Shape["c" | "d"];
export const j1: 0 = i1, j2: 0 = i2, j3: 0 = i3, j4: 0 = i4, j5: 0 = i5, j6: 0 = i6, j7: 0 = i7;
type Pick2<T, K extends keyof T> = { [P in K]: T[P] };
export const p1: Pick2<Shape, Named> = { a: 1, b: "s" }, p2: Pick2<Shape, Named> = { a: 1, b: "s" };

// Too complex to represent (TS2590), reported at each place.
export declare const big1: `${Digit}${Digit}${Digit}${Digit}${Digit}${Digit}`;
export declare const big2: `${Digit}${Digit}${Digit}${Digit}${Digit}${Digit}`;
export const big3: 0 = either(big1, big2), big4: 0 = either(big1, big2);
