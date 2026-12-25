// `Both` can never exist, so `Shape` is only the point. Testing `Both` for that takes the type of `label`, which takes `Shape` apart
// while the answer for `Both` is not known. tsgo keeps the union it gets then for good, if nothing has asked for `Shape` before;
// here `Options` has. With --fast tsrs asked in another order and reported errors where tsgo has none.
import type { Both, Options, Shape } from "./property";
export function title(o: Options): string { return o.title; }
export function impossible(both: Both): never { return both; }
export function xOf(shape: Shape): number { return shape.x; }
export const wrong: Shape = { kind: "circle" };
