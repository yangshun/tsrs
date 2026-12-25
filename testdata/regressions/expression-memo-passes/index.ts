// The same identifier or property access is checked again in later passes; its type may depend on the pass (constraint
// substitution), on narrowing at its place, on loops, and on parameters typed between the passes.
declare function id<T>(x: T): T;
declare function both<T>(a: T, f: (t: T) => T): T;
declare function over(x: number): number;
declare function over(x: string): string;
declare function nonNull(x: string): void;

function generic<T extends string | undefined, O extends { p: string | undefined }>(t: T, o: O) {
    if (t !== undefined && o.p) {
        nonNull(t); nonNull(o.p); nonNull(id(t)); nonNull(id(o.p));
        const a: number = id(t), b: number = id(o.p);
    }
    nonNull(t); nonNull(o.p); nonNull(id(o.p));
    both(t, u => { nonNull(u); nonNull(t); return t; });
}
function loops(o: { next?: { v: string | number } }) {
    let x: string | number | undefined, acc;
    while (over(x as string)) {
        x = both(x, y => { over(x); return y; });
        acc = [acc, x];
        if (typeof x === "string") { over(x); over(id(x)); x = 1; } else { over(x); x = o.next?.v; }
        over(o.next.v);
    }
    const n: boolean = acc;
    return over(o.next && o.next.v);
}
const rec = both({ a: 1 as number | string }, r => { const q = () => over(r.a); if (typeof r.a === "string") { over(r.a); return { a: r.a, b: r.c }; } return { a: over(r.a) }; });
function late() { over(z); const z = id(over(w)); const w: string = id(z); return z.missing ?? id(z.missing); }
const { a, b = a.x } = { a: { x: id(1) }, b: id("s") };
over(a); over(b); over(a.x);
class C { readonly k: number; j: string; constructor() { over(this.j); this.k = id(this.k); this.j = id(this.j); } m() { this.k = id(this.k); over(id(this).j); over(id(this.#p)); } #p = true; }
function assigned() { let v: string; both(v, w => v); v = "s"; both(v, w => v); const f = () => id(v); return f; }
// A parameter typed by a rest parameter of tuples: its type is asked for again under each pass's inference context.
type Action = [kind: "a", payload: number] | [kind: "b", payload: string];
declare function act<R>(first: R, f: (...args: Action) => R, g: (...args: Action) => void): R;
declare function tup<A extends [string, ...unknown[]], R>(a: (n: 0) => A, f: (...args: A | ["end", boolean]) => R): R;
act("s", (kind, payload) => { over(payload); if (kind === "a") { over(payload); return payload; } nonNull(payload); return id(payload); }, (kind, payload) => { if (kind === "b") { const n: number = payload; } });
const tr: boolean = tup(n => ["go", n], (k, v) => { if (k === "end") { nonNull(v); return v; } return id(v); });
// The generic overload is tried first and sees the type parameter; the concrete one sees its narrowed constraint.
type Shape = { k: "a"; v: string } | { k: "b"; v: number };
declare function shape<U>(x: U, y: U, z: number): U;
declare function shape(x: { k: "a"; v: string }, y: unknown, z: string): string;
function passes<T extends Shape, H extends { s: Shape }>(t: T, h: H, u: T | undefined) {
    if (t.k === "a") { shape(t, t, "z"); shape(t, t, 1).k; const bad: number = shape(t, 1, "z"); }
    if (h.s.k === "a") { shape(h.s, h.s, "z"); }
    if (u && u.k === "a") { shape(u, u, "z"); }
    if (t.k === "b") { shape(t, t, "z"); }
}
// References typed again while the loop around them is still being resolved.
declare function step<T>(x: T, f: (x: T) => void): T extends string ? number : T extends number ? boolean : string;
function transient(n: number) {
    let a: string | number | boolean = "s", b: string | number | boolean = 1;
    for (let i = 0; i < n; i++) {
        const c = step(a, x => { over(x); }), d = step(b, x => { over(x); });
        if (i % 2) { a = d; b = c; } else { a = c; }
        const e: never = a, g: never = b, h: never = c;
    }
    const r: never = a;
    return [a, b];
}
