// Inferring to the first overload asks for the type of `self`, which is being computed: it is any in the end.
interface Wanted<Q> { a: string; self(): Q }
export class S<Q> {
    a = 1;
    self() { return this.pick(this, 1); }
    pick<T>(s: Wanted<Q>, t: T): T;
    pick(s: object, t: number): "second";
    pick(s: unknown, t: unknown): unknown { return t; }
}
export const r: "?" = new S<1>().self();
