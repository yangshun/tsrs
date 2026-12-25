// The types of these declarations do not depend on the arguments with errors. They are first asked for by `uses.ts`.
import { Box, Hidden, Named, Plain, base, differs, each, either, ensure, fail, load, make, map, named, parse, pick, read, wrap } from "./lib";

export const one = { handle: make({ name: 1 }) };
export const nested = pick({ handle: make({ nam: "x" }), more: pick(make({}), { name: 2 }) });
export const typed = { rows: read<number[]>(1, { name: "x" }), named: named<{ name: "a" }, 1>(1) };
export const constraint = { value: named<{ nam: string }, 1>("x") };
export const counts = { few: read<string>("x"), many: make({ name: "x" }, "y", missing), types: read<string, number>("x", missing) };
export const overloads = { first: either(true), second: either(1, { name: 2 }), third: either("x"), other: differs(1), none: differs(true) };
export const generic = { a: parse<string>(1), b: parse<string>("x", 1), c: load<string>("x", 1), d: load<string>(1) };
export const boxes = [new Box<string>(1), new Box<string>("x", { size: 1 })];
export const made = { plain: new Plain({ nam: 1 }), hidden: new Hidden({ name: 1 }) };
export function returned(n: number) {
  return { handle: make({ name: n }), box: new Box<number>("x") };
}
export const arrow = (n: number) => [make({ name: n }).open({ name: n })];
export async function later() {
  return [await read<string>("x", {}), await read<string>("x", await read<number>(1, { name: "x" }))];
}
export function* steps() {
  yield { handle: make({ name: undefined }) };
  return [make({ name: null })];
}
export class Service extends base<Handled>(1) {
  own = { handle: make({ name: 0 }) };
  static shared = [make({ name: 0 })];
  get opened() {
    return [this.own.handle.open({ nme: "x" })];
  }
}
interface Handled { handled: boolean }
export default { handle: make({ name: [] }) };

// Functions in the arguments, with parameters that have their types from the call.
export const events = { handle: each((event, index) => { event.kind; index.length; const unused = 1; return missing; }) };

// Names that only such arguments use, and one that nothing uses.
const usedInArgument = "x";
const usedInFunction = "x";
const usedNowhere = "x";
export const names = { handle: make({ name: usedInArgument }), other: wrap(() => usedInFunction) };
export const early = { handle: make({ name: declaredLater }) };
const declaredLater = "x";
let unassigned: string;
export const before = { handle: make({ name: unassigned }) };

// Calls that narrow what follows them need their exact signature.
export function narrowed(value: unknown, how: number) {
  ensure(value, "number");
  if (how) return { value };
  fail({ nam: "x" });
}

// A declaration that an argument of its own names is circular, but not a property of the same name.
export function again(n: number) {
  return wrap(() => again(n - 1));
}
export const self = { value: wrap(() => self.value) };
export const [first] = [wrap(() => first)];
export class Recursive {
  static count = [wrap(() => Recursive.count)];
  field = { value: wrap(() => this.field) };
  method() {
    return [wrap(() => this.method())];
  }
  get getter() {
    return [wrap(() => this.getter)];
  }
}
export const handler = { value: wrap(() => one.handler), handler: wrap(() => ({ handler: 1 })) };

// A call with an error can get another overload, or other types for the type arguments that it does not have.
export const failed = { rows: named<Named>(1), mapped: map<number, string, Date>([1], (value) => value) };
export const passed = { rows: named<Named>("x"), mapped: map<number, string, Date>([1], () => new Date()) };
