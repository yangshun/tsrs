// The contextual type of a literal's member is asked for several times while the literal is checked, and the literal
// is checked once per pass and overload, each time with another contextual type or return mapper.
type Kind = { kind: "a"; value: "x" | "y"; on: (n: number) => void } | { kind: "b"; value: number; on: (s: string) => void };

declare function pick(o: { value: string; mode: string }): "wide";
declare function pick(o: { value: "x"; mode: "m"; extra: 1 }): "narrow";
const p1: "narrow" = pick({ value: "x", mode: "m", extra: 1 });
const p2: "narrow" = pick({ value: "x", mode: "m" });

declare function infer<T extends string, const C, O>(o: { t: T; c: C; o: O; list: [T, O]; f: (t: T, o: O) => void }): { t: T; c: C; o: O };
const r = infer({ t: "lit", c: { deep: { list: ["p", 1] } }, o: { deep: { list: ["p", 1] } }, list: ["lit", { deep: { list: ["q", 2] } }], f: (t, o) => { const n: number = t; const s: string = o; } });
const rt: "other" = r.t;
const rc: { deep: { list: ["z"] } } = r.c;
const ro: { deep: { list: string } } = r.o;

declare function wrap<T>(value: T): { value: T };
declare function make<T>(o: { inner: { value: T }; f: (t: T) => T }): T;
const m1: { k: "x" | "y"; flag: boolean } = make({ inner: wrap({ k: "x", flag: true }), f: t => ({ k: "y", flag: !t.flag }) });
const m2: { k: "x" | "y" } = make({ inner: { value: { k: "x" } }, f: t => ({ k: "w" }) });

const kinds: Kind[] = [
    { kind: "a", value: "x", on: n => n.toUpperCase() },
    { kind: "b", value: 1, on: s => s.toFixed() },
    { kind: "b", value: "x", on: s => s.length },
    { kind: "a", value: ("y"), on(n) { const s: string = n; } },
];
const key = "value";
const computed: { value: "x"; [k: string]: string } = { [key]: "z", other: 1 };

type Tree = { name: "leaf" | "node"; children?: Tree[]; pair?: ["l", "r"]; visit?: (t: Tree, name: "leaf") => void };
const tree: Tree = { name: "node", children: [{ name: "leaf", pair: ["l", "r"] }, { name: "node", pair: ["r", "l"], children: [{ name: "lief", visit(t, n) { const x: number = n; } }] }] };

// Mapped and return-mapped contextual types, checked in several passes.
declare function machine<S extends string, E>(c: { initial: S; states: { [K in S]: { on?: { [N in S]?: S }; run?: (e: E) => S } }; event: E }): S;
const s: "on" = machine({ initial: "off", states: { off: { on: { off: "off" }, run: e => e.go }, on: { on: { off: "offf" } } }, event: { go: "on" as const } });

/** @deprecated */
type Old = { nested: { again: { value: "deep"; f: (n: number) => string } } };
const old: Old = { nested: { again: { value: "deeep", f: n => n } } };
