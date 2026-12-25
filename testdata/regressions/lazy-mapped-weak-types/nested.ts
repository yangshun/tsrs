// `R` is asked for its names while `P` is not resolved, and whether it is weak afterwards.
interface T { a: string; b: number }
type P = Partial<T>;
type R = Readonly<P>;
type I = Pick<T, 'a'> & R;
declare const i: I;
export const ia: string = i.a;
declare const p: P;
export const { ...rest } = p;
declare const s: { foo: number };
export const r: R = s;
