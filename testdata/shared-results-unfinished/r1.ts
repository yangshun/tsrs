import type { T } from "./types"; import { key } from "./key"; declare const t: T;
type Slow<N extends unknown[]> = N["length"] extends 5 ? N : Slow<[...N, 1]>;
const slowed: Slow<[]>["length"] = 5;
export const r1: "zz" = key;
