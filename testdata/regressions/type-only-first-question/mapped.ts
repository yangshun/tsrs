type Get<T> = { [K in "a" | "b"]: T extends { a: infer U } ? U : 1 };
export interface M extends Get<M> { c: 1 }
export declare const m: M;
