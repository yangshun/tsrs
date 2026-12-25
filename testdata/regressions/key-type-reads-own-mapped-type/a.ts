// The new name of the property is a type that reads the mapped type again, and tsgo stops at depth 100. A memo that nested
// one recording per level overflowed the stack.
export interface B {
  n: { [K in "n" as B[K]]: 1 };
}

export type M<T> = { [K in keyof T as T[K] extends 1 ? K : M<H>]: 1 };
type H = { a: 2 };
null! as keyof M<H>;
