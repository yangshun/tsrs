type W = (Bar<string> | { mode: 'slow'; more: 1 });
declare function make<T>(v: T): "lit" | "other";
declare function f(): void;
declare const bar: Bar<string>;
function g() {
    return { v: "", q: (bar.q, "lit") } satisfies W;
}
class Bar<T> {
    v!: T;
    q = ((g(), f)(), make(this.v));
}
const q: never = bar.q;
export {};
