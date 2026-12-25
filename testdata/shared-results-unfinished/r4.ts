import type { T } from "./types"; import { key } from "./key"; declare const t: T;
export const u = t.early; export const w: "zz" = null! as keyof T;
type Slow<N extends unknown[]> = N["length"] extends 17 ? N : Slow<[...N, 1]>;
const slowed: Slow<[]>["length"] = 17;
export const r4: "zz" = key;
