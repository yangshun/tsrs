// The value of `A.x` needs `B.y`, which needs `A.z`. tsgo comes to the circle from the argument in total.ts.
import { total } from "./total";
import { B } from "./b";
import { A } from "./a";
export const n: number = total.v;
export const w = B.w;
export const z: 1 = A.z;
export const start = 1;
