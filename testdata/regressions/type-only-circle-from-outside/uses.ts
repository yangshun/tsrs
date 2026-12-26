// first.ts and second.ts import each other. Which of their constants get `any` depends on the one that is asked for first,
// here by the argument in total.ts, which is not in their import circle.
import { start } from "./first";
import { loop, list } from "./second";
import { total } from "./total";
total();
export const a: never = start;
export const b: never = loop.v;
export const c: never = list[0];
