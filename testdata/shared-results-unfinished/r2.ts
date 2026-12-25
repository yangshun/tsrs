import type { T } from "./types"; import { key } from "./key"; declare const t: T;
export const u = t.early; export const w: "zz" = null! as keyof T;
type Slow<N extends unknown[]> = N["length"] extends 9 ? N : Slow<[...N, 1]>;
const slowed: Slow<[]>["length"] = 9;
export const r2: "zz" = key;
