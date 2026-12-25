// The contextual type `T & (string | undefined)` cannot change the type of `undefined`, but whether it is a context for
// literals asks for the constraint of `T`, which is circular. tsrs did not ask; the constraint was then found later, and
// there was a TS2322 more, for another form of the type. (The comments name `m` for --fast: it leaves out an argument
// that has nothing to do with a declaration around it.)
declare function choose<T>(from: () => T): "a";
type Ctx<T> = { v: T & (string | undefined) };
namespace N {
  export const k = choose(() => Box.prototype.m(null!));
}
class Box<X extends { q: typeof N.k }, T extends X["q"]> {
  m(ctx: (x: Ctx<T>) => void) {
    return [ctx({ v: { q: 1 } /* m */ }), ctx({ v: undefined /* m */ })];
  }
}
