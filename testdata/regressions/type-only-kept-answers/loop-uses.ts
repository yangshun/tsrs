import { first, second } from "./loop";
import { table } from "./loop-report";
export const r = table.r, f = first;
declare function pick(x: "a" | true): "some";
declare function pick(x: string | boolean): "all";
export const s: "all" = pick(second);
