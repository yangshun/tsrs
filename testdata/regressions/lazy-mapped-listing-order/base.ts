type Id<T> = { [K in keyof T]: T[K] };
type Box<T> = { [K in keyof T]: {} };
type T2 = { a: 2 } & Id<Id<A>>;
declare const v3: Box<T2> & {};
interface A extends Id<Pick<T2, "b">> { readonly b?: (A extends T2 ? number : "z") }
export {};
