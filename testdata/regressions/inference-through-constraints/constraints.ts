// None of the inner types mentions T, but tsgo infers to T through them: K and F stand for their constraints.
declare function pairs<T extends string>(
  x: { [K in T]?: Partial<Record<K, number>> & { [other: string]: unknown } },
  y: (t: T) => void,
): void;
pairs({ a: { b: 1 } }, (t) => t === "b");

declare function on<X, T>(x: X, handler: X extends infer F extends (a: T) => void ? F : never): T;
declare const cb: (a: string) => void;
export const s1: string = on(cb, cb);

declare function values<X, T>(x: X, dict: X extends infer F extends { [k: string]: T } ? F : never): T;
declare const d: { a: string };
export const s2: string = values(d, d);
