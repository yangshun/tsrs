// A property's contextual type read through a union, while the property of one constituent has a type that Go replaces
// later (contextual-memo-replaced-types reads it from the type itself).
type W = (Store | { size: () => string; more: 1 });
// `store.mode` gets the type `choose` returns while `initial` is being inferred, and Go replaces it by `any` afterwards.
// The contextual type of `mode` in `initial` has to follow.
declare function choose<T>(from: () => T): "fast" | "slow";
declare const store: Store;
function initial() {
    return { mode: store.mode === "slow" ? "fast" : "slow" } satisfies W;
}
class Store {
    mode = choose(initial);
}
export {};
