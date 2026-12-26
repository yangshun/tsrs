import { A } from "./a";
import { start } from "./uses";
declare function g(x: unknown): number;
export const total = { v: g(A.x) };
export const keep = start;
