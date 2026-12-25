interface Model<X> { x: X }
interface A<T = A<1> extends A<1> ? 1 : 2> extends Model<A> { t: T }
interface B<T = B<1> extends { t: infer I } ? 1 : 2> extends Model<B> { t: T }
type Q<X> = X extends D | { z: infer I } ? 1 : 2;
interface D<T = Q<{ a: 1 }>> { p: 1; t: T }
export const f = (a: A, b: B, d: D): 1 => a.t || b.t || d.t;
