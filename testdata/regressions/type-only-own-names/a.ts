// `--fast` leaves out arguments that cannot change the type of a call (typeonly.rs), but not where the argument names the
// declaration that it is part of: that is circular (TS7022, TS7023, TS7024). Here are the ways to write that name.
import * as self from "./a";
import { renamed as other } from "./a";
declare function wrap(get: (x: never) => unknown): Handle;
declare function take(value: { late: Handle[] }): Handle;
interface Handle { handled: boolean }

export class Breaks { field = { v: wrap(() => this
  .field) }; }
export class Marks { field = { v: wrap(() => this!.field) }; more = { v: wrap(() => (this).more) }; }
export class Elements {
  field = { v: wrap(() => this["field"]) };
  static fixed = [wrap(() => Elements["fixed"])];
  method() { return [wrap(() => this["method"]())]; }
}
export class Patterns { field = { v: wrap(() => { const { field } = this; return field; }) }; }
export class Aliases { method() { const that = this; return [wrap(() => that.method())]; } }
export class Instances { method() { return [wrap(() => new Instances().method())]; } }
export class Parameters { method() { return [wrap((x: Derived) => x.method())]; } }
export class Derived extends Parameters {}
export class Whole { late = [take(this)]; static late = [take(Whole)]; }
export class Private { #own = { v: wrap(() => this.#own) }; get own() { return this.#own; } }
export class Accessors { get field() { return [wrap(() => this ?.field)]; } }

export namespace Space {
  export const inside = { v: wrap(() => Space.inside) };
  export function call() { return [wrap(() => Space . call())]; }
  export namespace Inner { export const deep = { v: wrap(() => Space.Inner.deep) }; }
}
export const itself = { v: wrap(() => self.itself) };
export const renamed = { v: wrap(() => other) };
export const [first] = [wrap(() => self.first)];

export const quoted = { "q"() { return [wrap(() => this.q())]; } };
export const computed = { ["c"]() { return [wrap(() => this.c())]; } };
export function expando() {}
expando.extra = { v: wrap(() => expando.extra) };
export default { v: wrap(() => self.default) };

// None of these is circular: the same name is another declaration's.
declare const user: { id: number; name: string; self: { id: number } };
export const id = { v: wrap(() => user.id) };
export const name = { v: wrap(() => user . self?.id) };
export class Others { size = { v: wrap(() => this.length) }; length = 1; method() { return [wrap(() => this.size)]; } }
export const literal = { value: wrap(() => user.id), id: wrap(() => user.id) };
