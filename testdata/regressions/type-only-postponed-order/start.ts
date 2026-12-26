// The checker of this file leaves out the arguments in z.ts and a.ts. If it checks loop.ts later, it evaluates them first,
// in this order: that of z.ts asks for `state`, the other one for `before`.
import { z } from "./z";
import { a } from "./a";
export const n: number = z.v;
export const m: number = a.v;
export const start = 1;
