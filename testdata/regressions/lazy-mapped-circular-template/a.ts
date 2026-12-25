// tsgo gets the template of a mapped type before the type that it maps over. That is where it finds that `T1` is circular;
// with --fast tsrs left the template for later and lost the error.
type Id<T> = { [K in keyof T]: 1 };
type Deep<T> = { [K in keyof T]: T1 };
type T1 = Id<T2>;
interface B extends T2 {}
type T2 = Deep<B> & { b: 1 };
export type { B };
