import type { T } from "./types"; import { key } from "./key"; declare const t: T;
type Slow<N extends unknown[]> = N["length"] extends 13 ? N : Slow<[...N, 1]>;
const slowed: Slow<[]>["length"] = 13;
export const r3: "zz" = key;
