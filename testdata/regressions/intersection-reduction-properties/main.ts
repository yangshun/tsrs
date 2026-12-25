// getReducedType tests every property name that two constituents of an intersection share, without keeping the
// property (checker_11.rs, intersection_property_reduces_to_never). What is asked of the same property afterwards must
// come out as if it had been created by that test: its type, optionality, readonliness, declarations and the message
// for an intersection reduced to never.

// All optional: never reduces, although `kind` is `undefined` alone.
interface OptionalA { kind?: "a"; size?: number; readonly label?: string; onlyA?: boolean }
interface OptionalB { kind?: "b"; size?: 1 | 2; readonly label?: string; onlyB?: boolean }
type Optional = OptionalA & OptionalB;
declare let optional: Optional;
const optionalKind: "a" = optional.kind;
const optionalSize: string = optional.size;
optional.label = "x";
const optionalOnly: string = optional.onlyA;
optional = { kind: "a", size: 3 };

// One required: a discriminant that is never.
interface TaggedA { tag: "a"; value: number }
interface TaggedB { tag: "b"; value: string }
type Tagged = TaggedA & TaggedB;
declare let tagged: Tagged;
tagged.value;
const taggedOrOptional: (TaggedA & TaggedB) | string = 1;

// Not a discriminant: the property is never, the intersection is not.
type Disjoint = { value: number; both: string } & { value: string; both: string };
declare let disjoint: Disjoint;
const disjointValue: number = disjoint.value;
const disjointBoth: number = disjoint.both;

// More than two constituents: the type of the property is deferred.
type Deferred = { k: 1 | 2; p: string } & { k: 2 | 3; p: string } & { k: 3 | 1; q: number };
declare let deferred: Deferred;
deferred.p;
type DeferredLeft = { k: 1 | 2; p: string } & { k: 2 | 3; p: string } & { k: 2; q: number };
declare let deferredLeft: DeferredLeft;
const deferredK: 1 = deferredLeft.k;

// Instantiations of one generic type, some properties with one type and some with two.
interface Box<T> { item: T; count: number; set(value: T): void }
type Boxes = Box<string> & Box<number>;
declare let boxes: Boxes;
const boxesItem: boolean = boxes.item;
const boxesCount: string = boxes.count;
boxes.set(true);

// A private property that conflicts.
class PrivateA { private secret = 1; shared = "" }
class PrivateB { private secret = 1; shared = "" }
declare let conflicting: PrivateA & PrivateB;
conflicting.shared;

// Accessors with another write type.
class WriteA { get w(): string { return "" } set w(value: string | number) {} }
interface WriteB { w: string }
declare let write: WriteA & WriteB;
write.w = 1;
write.w = true;

// Properties of one constituent only, read again and listed.
type Many = { a: 1; b: 2 } & { c: 3 } & {};
declare let many: Many;
const manyA: "a" = many.a;
const manyAgain: "a" = many.a;
const manyKeys: "z" = null! as keyof Many;
const manyMapped: { [K in keyof Many]: string } = many;
const missing = many.nope;
many.toString().nope;

// Type variables and primitives.
function generic<T extends { kind: "a"; n?: number }>(x: T & { kind: "b" }, y: T & { n?: string }) {
  const kind: "c" = x.kind;
  const n: boolean = y.n;
}
declare let branded: string & { length: 3; brand: 1 };
const brandedLength: 4 = branded.length;

// Members that are still being resolved when the intersection is reduced.
interface Node1 { next: Node1 & { next: Node2 }; id: "n1" }
interface Node2 extends Pick<Node1, "next"> { id: "n2" }
declare let node1: Node1;
const nextId: "x" = node1.next.id;
const nextNextId: "x" = node1.next.next.id;

import { fixed } from "./defined.js";
declare let withFixed: typeof fixed & { kind: string };
withFixed.kind = "b";
