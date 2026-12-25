// The type of `{ ...b, ...o }` has the symbol of Opt's type literal and no mapper. Its member foo is a T.
interface C { x?: string }
type Opt<X> = { foo: X };
function f<B extends object, T extends C>(b: B, o: Opt<T> | undefined, cb: (t: T) => void) {
  return { ...b, ...o };
}
export const r: { a: number; foo?: { x?: string; y?: string } } = f({ a: 1 }, undefined, (t) => t.y);
