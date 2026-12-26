import { Copies } from "./uses";
import type { Slow } from "./slow";
declare function report(x: unknown): number;
export const wait: Slow = "1234";
export const total = { v: report(Copies.X) };
// If somebody asks for `X` first, `B` is 0 and `C` is 1. A checker that finds that out has left out the argument above, and is
// replaced. Another one must not take the type of `label` from it.
export enum Values { A = 1, B = Copies.X, C }
export const label = `${Values.C}` as const;
