// `Table<1>` is made while the computed name `key` is looked for, so it has no members; `Table<infer I>` has one later.
interface Table<T> { [key]: 1 }
interface Reader { field: { p: 1 } extends Table<Holder> & { z: infer I } ? I : 2 }
type Find<X> = X extends Holder | Table<infer I> ? I : 2;
declare function find<X>(x: X): Find<{ first: 1 }>;
declare const reader: Reader;
class Holder { first = find(reader); }
const key = null! as [{ m(x: Reader): 1 }] extends [infer W] ? W extends Table<infer I> | { m(x: infer J): any } ? "a" : "b" : "b";
export const found: Find<{ p: 1 }> = 0;
