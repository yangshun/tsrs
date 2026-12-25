// Three shortcuts of checker_10.rs and checker_11.rs that must not show: the properties of an intersection are taken
// from the lists of its constituents, a mapped type member gets the modifiers property it was listed from, and a name
// is looked up once in each object type that the constituents of a large union share (UnionLeaves, 32 or more).
import { fixed } from "./defined.js";
import * as ns from "./module.js";

type Digit = "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9";
type Key = `${"0" | "1" | "2" | "3" | "4"}${Digit}`; // 50 constituents

interface Shared { readonly id: string; size?: number; shared: boolean; toString(): string }
interface Generic<T> { item: T; pick(value: T): T; [Symbol.iterator]?: T }
class Base { protected guarded = 1; inherited = "" }
class Derived extends Base { own = 1 }

type Variant<K extends string> = { kind: K } & Shared & Generic<K> & { [P in `only${K}`]: K };
type Large = { [K in Key]: Variant<K> }[Key];
declare let large: Large;

// In every constituent through a shared type, in every one with its own type, in one, in none, and from Object.
const id: number = large.id;
const id2: number = large.id;
large.id = "";
const size: string = large.size;
const kind: "00" = large.kind;
const item: "00" = large.item;
const only: "00" = large.only07;
const none = large.nothing;
const hasOwn: string = large.hasOwnProperty;
const string: number = large.toString();
large.pick("00");
if ("only07" in large) {
  const narrowed: "08" = large.kind;
}
if (large.kind === "31") {
  const narrowed: "30" = large.only31;
}

// Mapped over the large union: distributed, and over its common properties.
type LargePartial = Partial<Large>;
declare let largePartial: LargePartial;
const partialKind: "00" = largePartial.kind;
const partialShared: number = largePartial.shared;
type LargeCommon = { [P in keyof Large]: Large[P] };
declare let common: LargeCommon;
const commonKeys: "zzz" = null! as keyof Large;
common.only07;
common.id = "";

// A large union with an index signature, a protected property and a primitive in it.
type Mixed = Large | { [name: string]: number } | Derived | string;
declare let mixed: Mixed;
mixed.id;
mixed.nothing;
mixed.length;
mixed.toString().nothing;

// The properties of an intersection, listed: order, shared names, optionality and modifiers.
type Listed = { b: 1; a: string } & { c?: 2; a: "x"; readonly d: 3 } & Shared & { readonly shared: true; b?: 1 } & {};
declare let listed: Listed;
const listedMissing: Listed = { b: 1 };
const listedKeys: "zzz" = null! as keyof Listed;
type Copy<T> = { [P in keyof T]: T[P] };
declare let copy: Copy<Listed>;
const copied: { a: number } = copy;
copy.d = 3;
copy.shared = true;
copy.c = "c";
const required: Required<Listed> = copy;
type Mutable<T> = { -readonly [P in keyof T]-?: T[P] };
declare let mutable: Mutable<Listed>;
mutable.d = 4;
const mutableC: string = mutable.c;

// Two instantiations of one generic type, a class with a protected member, and a constituent without properties.
declare let boxes: Copy<Generic<"a"> & Generic<"a" | "b"> & {}>;
const boxesItem: number = boxes.item;
declare let classes: Copy<Derived & { own: 1 }>;
const classesOwn: string = classes.own;
classes.guarded;

// Keys whose names are not the names of the properties they come from, and names that are not strings.
declare const symbol: unique symbol;
type Keyed = { [symbol]: 1; 5: 2; "a-b": 3 } & { 5: 2; default: 4 };
declare let keyed: Copy<Keyed>;
const keyedSymbol: "s" = keyed[symbol];
const keyedNumber: "n" = keyed[5];
const keyedDash: "d" = keyed["a-b"];
const keyedDefault: "e" = keyed.default;
type Renamed<T> = { [P in keyof T as P extends "a" ? "b" : P]: T[P] };
declare let renamed: Renamed<{ a: 1; b: 2; c: 3 } & { c: 3 }>;
const renamedB: "b" = renamed.b;

// A module, an Object.defineProperty property, and a type listed while it is being resolved.
declare let module: Copy<typeof ns & { extra: 1 }>;
const moduleValue: string = module.value;
module.OnlyType;
module.Hidden;
declare let withFixed: Copy<typeof fixed & { kind: string; other: 1 }>;
withFixed.kind = "b";
const withFixedPlain: string = withFixed.plain;
interface Loop extends Copy<{ first: Loop } & { second: Loop; first: Loop }> { third: Copy<Loop & { first: Loop }> }
declare let loop: Loop;
const loopThird: number = loop.first.third.second.third;
