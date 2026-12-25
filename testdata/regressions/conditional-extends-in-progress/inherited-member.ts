// `any` as a base type has no properties: `a` is not required of `G<any>`.
declare const Mixin: new <T extends { a: 1 }>() => T;
class G<T extends { a: 1 }> extends Mixin<T> { g = 1 }
type U<X> = X extends G<any> ? 1 : 2;
type V<X> = X extends G<infer I> ? 1 : 2;
export const u: U<{ g: 1 }> = 0;
export const v: V<{ g: 1 }> = 0;
export const w: V<{ g: 1, a: 1 }> = 0;
