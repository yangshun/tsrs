// Ways to name a declaration in an argument of its own that a search for its name does not find.
import * as all from "./barrel";
declare function take(x: unknown): number;
declare function takeAll(x: { whole: { q: number } }): number;
declare function fail(): never;
export const sub = { q: take(all.names.sub) };
export const element = { q: take(all["names"].element) };
export const whole = { q: takeAll(all) };
export function callee(x: any) { switch ((callee)(0)) { case 1: fail(); } switch ((callee)(x)) { case 1: return 1; } }
export function asserted(x: any) { switch (asserted!(0)) { case 1: fail(); } switch (asserted!(x)) { case 1: return 1; } }
