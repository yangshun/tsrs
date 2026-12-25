import type { A, Empty, T1 } from "./own";
import type { Box, Id } from "./tools";
type T2 = { a: 2 } & Id<Id<B>>;
declare const v2: Box<T2> & {};
interface B extends Id<Pick<T2, "b">> { readonly b?: (B extends T2 ? number : "z") }
declare const a: A, v3: Empty<T1> & {};
export const b = a.b, k: keyof typeof v3 = "a";
