// `U` is less generic while `mode` is `any`, and an access of it was resolved then.
declare function choose<T>(from: () => T): { fast: 1; slow: 2 };
type At1<T> = T["a" | "b"] | "one";
type At2<T> = T["a" | "b"] | "two";
type At3<T> = T["a" | "b"] | "three";
type At5<T> = T["a" | "b"] | "five";
type Is<T> = [T] extends [{ z: 1 }] ? 1 : 2;
type G<T, X> = {
    [K in "a" | "b" as 0 extends 1 & T["mode"] ? K : T[K] extends { fast: 1 } ? X : never]: 1;
};
interface A { a: 5; b: 5 }
export function outer<X extends string>() {
    let first: Is<U>;
    class Store {
        static mode = choose(() => null! as At1<U>);
        static a = choose(() => [null! as At2<U>, null! as At3<U>]);
        static b = choose(() => 1);
    }
    type U = G<typeof Store, X> | A;
    const last: number = null! as At5<U>;
}
