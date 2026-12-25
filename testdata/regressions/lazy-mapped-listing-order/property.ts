type Filt<T> = { [K in keyof T as T[K] extends string ? never : K]: T[K] };
type T1 = T2 & Readonly<Filt<T3>>;
interface A {}
type T3 = B;
interface B { readonly d: T1["j"] }
type T2 = A & { a: 1 };
export {};
