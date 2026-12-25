import type { T } from "./types"; import { key } from "./key"; declare const t: T;
export const u = t.early; export const w: "zz" = null! as keyof T;
type Slow<N extends unknown[]> = N["length"] extends 25 ? N : Slow<[...N, 1]>;
const slowed: Slow<[]>["length"] = 25;
export const r6: "zz" = key;
