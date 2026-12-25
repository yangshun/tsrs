export interface H<A, B> {
    f: (x: A) => A;
    b: B;
    m: G<number> extends G<string> ? "yes" : "no";
}
export interface G<T> {
    value: T;
    self?: G<T[]>;
    h: H<string, T>;
}
