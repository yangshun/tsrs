export function outer<U>() {
  type C<T> = T extends B ? 1 : 2;
  class Foo<X> { x!: X }
  class B extends (Foo<C<{ [P in keyof U]: 1 }>>) { d = 1; }
  return new B();
}
