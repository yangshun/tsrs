// `Box<A>` and `Box<any>` are compared by their type arguments: the base types of neither are needed.
declare const Mixin: new <T>() => T;
// @ts-expect-error
class Box<T extends object> extends Mixin<T> { b = 1 }
type Q<X> = X extends Box<any> ? 1 : 2;
type R<X> = X extends Box<infer I> ? I : 2;
class F<X> { x!: X }
class A extends (F<Q<Box<A>>>) { a = 1 as const }
class B extends (F<R<Box<B>>>) { a = 1 as const }
export const n: 1 = new A().x;
export const m: 1 = new B().x;
