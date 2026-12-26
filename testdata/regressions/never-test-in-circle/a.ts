// Testing `Both` for never reads the type of its property `c` in a circle, while a part of it is unfinished. tsgo keeps the
// property made then. tsrs made it again later, from the finished types: a false TS2345 for `null! as A`.
type Id<T> = { [K in keyof T]: T[K] };
function f<T extends Partial<T> & Both>(x: T, y: T): T { const n: never = x; }
f(null! as A, null!);
f({}, {});
interface A extends Id<Both> { b: Q["a"] }
type Both = Pick<{ a: Q["b"] }, "c"> & ({ c: ({ [K in keyof Q]-?: K extends "a" ? Q : Q["a"] }) & ({ readonly [k: string]: A["b"] }) & ({}) });
type Q = ({ b: Both["b"] }) & ({ a: undefined; c?: Q });
export {};
