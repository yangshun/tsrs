import { start } from "./first";
declare function g(x: unknown): number;
export function total() { return { v: g([start]) }; }
