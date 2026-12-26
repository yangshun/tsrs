import "./key-uses";
import { key } from "./key-name";
declare function g(x: unknown): number;
declare const counts: Record<string, number>;
counts.a = 1;
export const table = { v: g(counts[key]), s: "x" };
