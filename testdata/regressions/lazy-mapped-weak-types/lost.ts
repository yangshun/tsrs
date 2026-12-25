// `keyof` leaves private and protected members out, so they decide nothing about whether a mapped type is weak.
// Partial of a class with only private or protected members: {} is not weak.
class C { private x = 1; }
class D { protected y = 1; }
class E { #z = 1; m() { return this.#z; } }
declare const s: { foo: number };
export const p1: Partial<C> = s;
export const p2: Partial<D> = s;
export const p3: Partial<E> = s;
export const p4: Readonly<C> = s;
export const p5: Partial<C & D> = s;

// a private required member and public optional ones: Readonly<F> is weak.
class F { private x = 1; a?: string; }
export const r1: Readonly<F> = s;
export const r2: Partial<F> = s;
class G { protected x = 1; a?: string; }
export const r3: Readonly<G> = s;
type Same<T> = { [P in keyof T]: T[P] };
export const r4: Same<G> = s;
class H { #x = 1; a?: string; m?() { return this.#x; } }
export const r5: Same<H> = s;
