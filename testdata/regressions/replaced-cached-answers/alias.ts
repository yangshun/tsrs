// Finding out what `A` is evaluates the initializer of the `export =` variable, which comes back to `A`.
import { A } from "./alias-target";
export const probe = A;
declare const u: { a: string | number };
if (typeof u[A] !== "string") { throw 0; }
const other = u.a;
const s: string = u.a;
if (u.a === other) { }
export const w = u.a;
