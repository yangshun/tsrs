// total.ts leads to a loop in a third file. tsgo looks at the argument of `g` and so asks for `first` before `second`, whose
// type is then what the loop has given it by that time.
import { total } from "./total";
import { second } from "./loop";
export const n: number = total.v;
export const t: never = second;
