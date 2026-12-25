export interface H<A, B> { a: A; g?: G<B[]>; }
export interface G<T> { value: T; self?: G<T[]>; h?: H<string, T[]>; }
