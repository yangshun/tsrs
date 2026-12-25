import type { T } from "./types"; import { key } from "./key"; declare const t: T;
type Slow<N extends unknown[]> = N["length"] extends 21 ? N : Slow<[...N, 1]>;
const slowed: Slow<[]>["length"] = 21;
export const r5: "zz" = key;
