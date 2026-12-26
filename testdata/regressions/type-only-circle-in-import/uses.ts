// The overload of `choose` depends on whether `chosen` or `make` is asked for first.
import { total } from "./total";
import { make } from "./circle";
export const n: number = total.v;
export const t: never = make();
