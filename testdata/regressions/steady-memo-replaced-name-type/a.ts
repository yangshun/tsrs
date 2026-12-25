// The name type of `G<Store<U>, U>` is computed twice: on the way to `mode`, whose initializer asks for the same type
// while `mode` is `any` for the moment, and again when `mode` has its type. The requests in `other` see the first one,
// which is generic. What they computed must not answer for the second, which is not.
type Wrap<K> = K extends string ? `w_${K}` : K;
type G<T extends { mode: unknown; other: unknown }, U> = {
    [K in "a" | "b" as 0 extends 1 & T["mode"] ? U & string : T["other"] extends { fast: 1 } ? Wrap<K> : never]: 1;
};
declare function choose<T>(from: () => T): { fast: 1; slow: 2 };
class Store<U> {
    first: keyof G<Store<U>, U> = null!;
    mode = choose(() => null! as keyof G<Store<U>, U>);
    other = choose(() => [
        null! as keyof G<Store<U>, U>,
        null! as keyof G<Store<U>, U>,
        null! as keyof G<Store<U>, U>,
        null! as keyof G<Store<U>, U>,
    ]);
    last(key: keyof G<Store<U>, U>) {
        const list: number = [key];
    }
}
export {};
