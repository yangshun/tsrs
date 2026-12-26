// The missing module `tslib` is reported once for each file, at the first place that needs it: in the argument.
import { first, second } from "./values";
export const a: number = first.v;
export const b = second.v;
export const start = 1;
