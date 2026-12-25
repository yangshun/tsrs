import type { T } from "./types"; import { key } from "./key"; declare const t: T;
type Slow<N extends unknown[]> = N["length"] extends 29 ? N : Slow<[...N, 1]>;
const slowed: Slow<[]>["length"] = 29;
export const r7: "zz" = key;
