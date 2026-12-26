// Every constant here is circular through an argument: the name in it leads back to the constant, each in another way. A
// checker that asks for the types from uses.ts has to see that before it leaves the argument out (statementgraph.rs).
import { hidden } from "./star";
import * as shapes from "./shapes";
import { other } from "./uses";
import { f } from "./flow";
declare function g(x: unknown): number;
declare function ofShape(x: { d: { v: number } }): number;
export const keep = other;

// star.ts has a `hidden` of its own, but does not export it.
export const star = { v: g(hidden) };

export namespace Outer.Inner { export const list = [nested]; }
export namespace Outer { export const nested = { v: g(Inner.list) }; }

// The constraint of `T` does not see the parameter `shape`.
const shape = { d: null! as typeof param };
function pick<T extends typeof shape>(shape: T | null) { return null! as T; }
export const param = { v: ofShape(pick(null)) };

// flow.ts assigns the property.
export const assigned = { v: g(f.x) };

// The first name in `shapes.Shape` is a namespace, whatever the variable is.
function load(text: string) {
  const shapes = JSON.parse(text) as shapes.Shape;
  return shapes;
}
export const shadowed = { v: ofShape(load("")) };

export class Self {
  a = { v: g(((x: typeof this.b) => x)(null!)) };
  b = [null! as typeof this.a];
}

// The instances of the class have the members of the interface.
export interface Both { merged: typeof merged }
export class Both { other = 1; }
export const merged = { v: g(new Both().merged) };
