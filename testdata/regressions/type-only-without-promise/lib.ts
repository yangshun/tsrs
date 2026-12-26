// Without a global `Promise` the error at `f` is reported when its return type is asked for, and only then.
import { value } from "./publisher";
export async function f() {}
export const used = value.p;
