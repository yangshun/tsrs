// The same for the properties of a JSX element.
declare function choose<T>(from: () => T): "a";
interface A { kind?: {}; f: (x: number) => void }
interface B<T extends { mode: unknown }> { kind: T["mode"]; f: (x: string) => void }
type U = A | B<typeof N>;
declare global { namespace JSX { interface Element {} interface IntrinsicElements { box: U } } }
let first: U["kind"];
const one = <box f={x => { x satisfies string }} />;
const two = <box f={x => { x satisfies string }} />;
const three = <box f={x => { x satisfies string }} />;
namespace N {
    export const mode = choose(() => ({ f: null! } satisfies U));
}
export {};
