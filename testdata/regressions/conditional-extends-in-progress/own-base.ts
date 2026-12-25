type C<T> = T extends B ? 1 : 2;
class Foo<X> { x!: X }
class B extends (Foo<C<B>>) { d = 1; }
export const b: 1 = new B().x;
