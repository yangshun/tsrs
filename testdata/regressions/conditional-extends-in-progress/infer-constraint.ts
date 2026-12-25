// The constraint of a type parameter without an inference is asked for, but not compared with anything.
class A<T = { p: 1 } extends { a: infer I extends A } | { a: infer J } ? 1 : 2> { t!: T }
class Own { own = 1; }
class B<T = Own extends Other<infer I extends B> ? 1 : 2> { t!: T }
class Other<T> { other!: T }
class Model<X> { x!: X }
const Base = Model<(new () => Own) extends Other<infer I extends Derived> ? 1 : 2>;
class Derived extends Base { }
export const n: 1 = new Derived().x;
