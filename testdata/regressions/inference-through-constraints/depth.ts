// The walk to `end` meets the type that the walk to `w` gave up at because of its depth, so src.b is no candidate of
// the priority of src.c, and T is number.
interface Stop<X> { s: X }
interface W<A, X> { inner: A extends Stop<any> ? string : W<Stop<X>, X>; opt?: A }
interface SW<A, X> { extra: 1; inner: A extends Stop<any> ? string : SW<Stop<X>, X> }
interface Of<A, X> { w: W<A, X>; sw: SW<A, X>; end: W<Stop<X>, X> | A }
export function g<O>(s0: Of<number, O>["sw"]) {
  function pick<T>(x: { a: Of<T, O>["w"]; b: Of<T, O>["end"]; c: T }): T { return null!; }
  const src = { a: s0, b: s0.inner, c: 1 };
  const r: number = pick(src);
  return r;
}
