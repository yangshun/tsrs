import type { T } from "./types"; import { key } from "./key"; declare const t: T;
type Slow<N extends unknown[]> = N["length"] extends 37 ? N : Slow<[...N, 1]>;
const slowed: Slow<[]>["length"] = 37;
export const r9: "zz" = key;
