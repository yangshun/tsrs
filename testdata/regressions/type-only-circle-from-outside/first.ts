import { loop, list } from "./second";
declare function wrap<T>(f: () => T): { v: T };
declare function two<T>(x: T, f: (x: T) => unknown): T[];
export const wrapped = wrap(() => loop.v);
export const start = two(start, (x) => list[0]);
