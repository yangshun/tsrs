// The members of a mapped type over `keyof T` are made from the properties of `T` without looking them up again.
enum E1 { A = "x", B = "y" }
enum E2 { A = "x", C = "z" }

type Id<T> = { [K in keyof T]: T[K] };
type Flip<T> = { -readonly [K in keyof T]?: T[K] };
type Strict<T> = { readonly [K in keyof T]-?: T[K] };
type Key<T> = { [K in keyof T]: K };

// Two enum members with one value name one property, whose key type is their union; a mapped type over that type has
// that union as the key of one property.
type Dup = { [K in E1.A | E2.A | E1.B]: K };
type DupId = Id<Dup>;
type DupKey = Key<DupId>;
declare const dup: DupKey;
const e1: number = dup.x;
const e2: number = dup.y;
const e3: { y: E1.B } & { x: E2 } = dup;

// Unique symbols, numeric names, names that need quotes and names that look reserved.
declare const sym: unique symbol;
interface Names { [sym]?: 1; 0: "zero"; 1.5?: "half"; "a b": string; __proto__: number; __x: 1; [Symbol.iterator]: 2; default: 3 }
declare const names: Flip<Names>;
const f1: string = names;
const f2: number = names[0];
const f3: number = names[1.5];
const f4: number = names[sym];
const f5: string = names[Symbol.iterator];
const f6: string = names.__x;
const f7: string = names.default;
declare const strict: Strict<Names>;
strict["a b"] = "";
const g1: string = strict[sym];

// Private and protected members are not keys.
class C { private p = 1; protected q = 2; readonly r = 3; s?: number; get t() { return 1 } m() {} }
declare const c: Id<C>;
c.p;
c.q;
c.r = 3;
const h1: string = c.s;
const h2: { p: 1 } = c;

// Members of the union, intersection and array types a homomorphic mapped type is made over, and index signatures.
declare const u: { [K in keyof ({ a: 1; b: 2 } | { b: 3; c: 4 })]: K };
u.a;
const i1: string = u.b;
declare const n: Id<{ z: 1; y?: 2 } & { x: 3; y?: 4 } & { [k: string]: unknown }>;
const j1: string = n;
const j2: string = n.y;
const j3: boolean = n.other;

// Renamed keys: names can come up more than once, and a member's own key type is kept.
type Renamed<T> = { [K in keyof T as K extends "a" | "b" ? "ab" : K]: K };
declare const renamed: Renamed<{ a: 1; c: 2; b: 3 }>;
const k1: number = renamed.ab;
const k2: number = renamed.c;

// Keys that are not from a property of the modifiers type.
declare const picked: Pick<{ a?: 1; readonly b: 2; c: 3 }, "c" | "b" | "a">;
const l1: string = picked;
picked.b = 2;
declare const record: Record<"one" | "two" | 3, boolean>;
const l2: string = record;
const l3: string = record[3];

// The declared order of the members in messages, and the declaration a missing one points at.
interface Base { b1: 1; b2: 2 }
interface Derived extends Base { d1: 3; b2: 2; d2: 4 }
const o1: Id<Derived> = {};
const o2: Id<Derived> = { d1: 3, d2: 4 };
const o3: string = null! as Id<Id<Derived>>;

// Assertion functions through a mapped type use the origin of the member.
interface Asserts { check(value: unknown): asserts value is string; fn: (value: unknown) => asserts value is number }
declare const asserts: Id<Asserts>;
function narrow(value: unknown, other: unknown) {
  asserts.check(value);
  const q1: number = value;
  asserts.fn(other);
  const q2: string = other;
}
const inferred = { check: null! as Id<Asserts> };
function narrow2(value: unknown) {
  inferred.check.fn(value);
}

// A type-only export of a module is not a member.
import * as ns from "./b";
declare const module: Id<typeof ns>;
module.value;
module.OnlyType;
module.Hidden;
