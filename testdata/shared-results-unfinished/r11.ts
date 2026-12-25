import type { T } from "./types"; import { key } from "./key"; declare const t: T;
type Slow<N extends unknown[]> = N["length"] extends 45 ? N : Slow<[...N, 1]>;
const slowed: Slow<[]>["length"] = 45;
export const r11: "zz" = key;
