import { report } from "./run";
// A checker that takes this file before run.ts leaves out the argument of `str` there.
export const used = [report()];
