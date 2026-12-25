// The union lists the `kind` that was made first, from a type that was `any` for the moment; looking it up by name finds the
// one made last, which is no discriminant. The list is only used from the second literal on.
declare function choose<T>(from: () => T): "a";
interface A { kind?: {}; f: (x: number) => void }
interface B<T extends { mode: unknown }> { kind: T["mode"]; f: (x: string) => void }
type U = A | B<typeof N>;
declare const u: U;
const first = u.kind;
const one: U = { f: x => { x satisfies string } };
const two: U = { f: x => { x satisfies string } };
namespace N {
    export const mode = choose(() => ({ f: null! } satisfies U));
}
export {};
