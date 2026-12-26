import { other } from "./uses";
import { assigned } from "./values";
declare function g(x: unknown): number;
declare let value: unknown;
export const keep = other;
function check(x: unknown): asserts x is typeof narrowed {}
// The control flow has the calls in this initializer too.
export const checked = (check(value), 1);
export const narrowed = { v: g(value) };

// A property of a function, in an initializer whose own type is written.
export function f() {}
export const count: number = (f.x = [assigned], 1);
