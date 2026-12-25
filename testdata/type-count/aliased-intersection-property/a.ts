// Reducing `P & Q` intersects the types of `p` in both, which are one type: an intersection with an alias. tsgo's cache
// keys intersections by their alias too, so that makes the same intersection without one, a new type.
type Both = { a: 1 } & { b: 2 };
interface P { p: Both; q: 1 }
interface Q { p: Both; r: 2 }
declare const p: P;
declare const q: Q;
p.p;
q.p;
declare const both: P & Q;
both.q;
