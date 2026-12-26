import { start } from "./uses";
declare function g(x: unknown): number;
export const first = { v: g(async () => 1) };
export const second = { v: async () => 2 };
export const keep = start;
