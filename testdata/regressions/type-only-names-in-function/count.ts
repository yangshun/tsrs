import "./count-uses";
import { key } from "./count-name";
declare function g(x: unknown): number;
declare const counts: Record<string, number>;
const n = counts[key]++;
export const table = { v: g(counts.a), s: "x" as const };
