// The same circle, but this file makes the instances itself: tsgo prints the error, whichever file is checked first.
export type Same<T> = { [K in keyof T]: T[K] };
export type Empty<T> = { [K in keyof T]: {} };
export type T1 = { a: 2 } & Same<Same<A>>;
declare const v1: Empty<T1> & {};
export interface A extends Same<Pick<T1, "b">> { readonly b?: (A extends T1 ? number : "z") }
