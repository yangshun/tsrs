// The constraint of `A` leads to those of `B` and `C`. The argument in total.ts asks for the one of `C` first.
import { total } from "./total";
import { Box } from "./box";
export const n: number = total.v;
new Box<string, string, number>(1);
export const start = 1;
