type Mut<T> = { -readonly [K in keyof T]: T[K] };
type ReqMut<T> = { -readonly [K in keyof T]-?: T[K] };
type Opt<T> = { [K in keyof T]?: T[K] };
type T1 = Opt<{}> & Mut<B>;
interface B extends Pick<ReqMut<T1>, "a">, B { readonly g: keyof B }
export {};
