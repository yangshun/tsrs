// The same with a constituent that names no property in common, and one that is resolved before.
interface Sub extends Both { b: 1 }
interface A { a: { b: 1 }; [k: number]: { b: 1 } }
type Both = { z: 1 } & Readonly<A> & { [K in keyof A]: K extends "a" ? { c: 1 } : Both["a"] };
declare const both: Both, a: Readonly<A>;
export const shown: null[] = [a.a, both.a, both[0], both.z];
export type { Sub };
