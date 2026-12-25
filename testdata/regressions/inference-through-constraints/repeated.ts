// Inferring from "x" to `keyof T` makes a new candidate each time: once for a and b together.
interface D<T, U> { k: keyof T; u: U; m<E>(e: E): void }
declare function f<T, U, V>(x: { a: D<T, U>; b: D<T, U> | V }): T;
declare const s: { k: "x"; u: number; m<E>(e: E): void };
type Equal<A, B> = (<G>() => G extends A ? 1 : 2) extends (<G>() => G extends B ? 1 : 2) ? true : false;
export const r = f({ a: s, b: s });
export const check: Equal<typeof r, { x: any }> = true;
