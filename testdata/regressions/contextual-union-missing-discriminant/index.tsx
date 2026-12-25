// A literal or JSX element that lacks an optional discriminant takes the constituents that accept `undefined` for it.
// Each union is used several times: which missing members can matter is remembered per union from the second use on.
type P =
    | { mode?: undefined; size?: "s" | "m"; other?: 1; cb: (x: number) => void }
    | { mode: "a"; size?: "s"; other?: 2; cb: (x: string) => void }
    | { mode: "b"; size: "l"; other?: 1; cb: (x: boolean) => void };
const p1: P = { cb: x => x.nope1 };
const p2: P = { cb: x => x.nope2 };
const p3: P = { cb: x => x.nope3, size: "s" };
const p4: P = { mode: "a", cb: x => x.nope4 };
const p5: P = { mode: "b", size: "l", cb: x => x.nope5 };
const p6: P = { cb: x => x.nope6, other: 1 };
const ps: P[] = [{ cb: x => x.nope7 }, { mode: "a", cb: x => x.nope8 }, { cb: x => x.nope9, other: 2 }];

declare namespace JSX { interface Element { e: 1 } interface ElementChildrenAttribute { children: {} } }
type Q = { href?: undefined; onAct: (e: number) => void; children?: undefined } | { href: string; onAct: (e: string) => void; children?: string } | { href?: undefined; as: "x"; onAct: (e: boolean) => void };
declare function Comp(p: Q): JSX.Element;
const q = [
    <Comp onAct={e => e.nope1} />,
    <Comp onAct={e => e.nope2} />,
    <Comp href="h" onAct={e => e.nope3} />,
    <Comp as="x" onAct={e => e.nope4} />,
    <Comp onAct={e => e.nope5} />,
    <Comp href="h" onAct={e => e.nope6}>text</Comp>,
];
// Constituents whose answer the type flags do not tell.
function generic<T extends string | undefined>() {
    type G = { k?: T; f: (x: number) => void } | { k: "lit"; f: (x: string) => void } | { k?: undefined; f: (x: boolean) => void };
    const g: G[] = [{ f: x => x.nope1 }, { f: x => x.nope2 }, { k: "lit", f: x => x.nope3 }, { f: x => x.nope4 }];
}
