import { start } from "./default-uses";
declare function g(y: unknown): number;
export const asked = { v: g(null! as Box) };
export const first = (null! as Box) ? "k" : "l" as const;
export interface Box<T = typeof first> { t: T }
export const keep = start;
