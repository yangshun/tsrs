// The same when the arguments of a call are checked with their file (--fast).
import { type Both, Drawing, type Shape } from "./postponed";
export const name = new Drawing("point").name;
export function impossible(both: Both): never { return both; }
export function xOf(shape: Shape): number { return shape.x; }
export const wrong: Shape = { kind: "circle" };
