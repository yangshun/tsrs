class C { private x = 1; }
type A1 = { foo: number } extends Partial<C> ? "yes" : "no";
export const a1: A1 = "yes";
class D { protected x = 1; }
declare function f(p: Partial<D>): 1;
declare function f(p: unknown): 2;
declare const s: { foo: number };
export const r: 1 = f(s);
class E { private x = 1; }
declare function g<T extends Partial<E>>(p: T): void;
g(s);
class F { private x = 1; }
export const arr = [s].filter((x): x is { foo: number } & Partial<F> => true);
type N<T> = T extends Partial<F> ? T : never;
export const n: N<{ foo: number } | { bar: string }> = s;
class G { private x = 1; a?: string }
type A2 = { foo: number } extends Readonly<G> ? "yes" : "no";
export const a2: A2 = "no";
