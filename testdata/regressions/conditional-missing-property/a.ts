// --fast takes the false branch at once when the check type lacks a property that the extends type requires. Each `const`
// below shows the branch in its error.
type Tag<T> = [T];
declare function show<T>(): Tag<T>;

// One property is there and the other is not; an optional one is not needed.
type Both<C> = C extends { a: infer A; b: infer B } ? ["yes", A, B] : "no";
export const both1: 0 = show<Both<{ a: 1 }>>();
export const both2: 0 = show<Both<{ a: 1; b: 2 }>>();
export const both3: 0 = show<Both<{ a: 1; b?: 2 }>>();
type Maybe<C> = C extends { a: infer A; b?: infer B } ? ["yes", A, B] : "no";
export const maybe1: 0 = show<Maybe<{ a: 1 }>>();
export const maybe2: 0 = show<Maybe<{ b: 1 }>>();

// Every constituent of a union has to miss one, and an intersection requires what its constituents require.
type Memo<T> = { (): void; kind: "memo" } & { readonly type: T };
type Lazy<T> = { (): void; kind: "lazy" } & { readonly result: T };
type Inner<C> = C extends Memo<infer T> | Lazy<infer T> ? ["yes", T] : "no";
export const inner1: 0 = show<Inner<{ (): void; kind: "memo" }>>();
export const inner2: 0 = show<Inner<{ (): void; kind: "lazy"; result: string }>>();
export const inner3: 0 = show<Inner<() => void>>();

// Primitives, arrays and functions have the members of their global types.
type Long<C> = C extends { length: infer L } ? ["yes", L] : "no";
export const long1: 0 = show<Long<"text">>();
export const long2: 0 = show<Long<42>>();
export const long3: 0 = show<Long<string[]>>();
export const long4: 0 = show<Long<[1, 2]>>();
export const long5: 0 = show<Long<() => void>>();
export const long6: 0 = show<Long<{}>>();
export const long7: 0 = show<Long<any>>();
export const long8: 0 = show<Long<never>>();
export const long9: 0 = show<Long<undefined>>();
export const long10: 0 = show<Long<string | number>>();
type Text<C> = C extends { toString(): string } ? "yes" : "no";
export const text1: 0 = show<Text<{ a: 1 }>>();

// Interfaces with bases, classes, index signatures and mapped types.
interface Base {
  id: number;
}
interface Named<T> extends Base {
  name: T;
}
type NameOf<C> = C extends Named<infer T> ? ["yes", T] : "no";
export const name1: 0 = show<NameOf<{ name: "x" }>>();
export const name2: 0 = show<NameOf<{ name: "x"; id: 1 }>>();
class Hidden {
  private secret = 1;
  shown = 2;
}
export const hidden1: 0 = show<Hidden extends { shown: infer T } ? ["yes", T] : "no">();
export const index1: 0 = show<Both<{ [key: string]: 1 }>>();
export const mapped1: 0 = show<Both<{ [K in "a" | "b"]: K }>>();
export const mapped2: 0 = show<Both<Record<"a", 1>>>();

// Still generic: the conditional type stays deferred, whatever the object part requires.
export function deferred<T, U extends { a: 1 }>(x: { b: 1 } extends { a: 1 } & T ? 1 : 2, y: Both<U>, z: Both<{ a: T }>) {
  const x1: 2 = x;
  const y1: "no" = y;
  const z1: "no" = z;
  return [x1, y1, z1];
}
