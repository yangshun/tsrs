// `store.mode` gets the type `choose` returns while `initial` is being inferred, and Go replaces it by `any` afterwards.
// The contextual type of `mode` in `initial` has to follow.
declare function choose<T>(from: () => T): "fast" | "slow";
declare const store: Store;
function initial() {
    return { mode: store.mode === "slow" ? "fast" : "slow" } satisfies Store;
}
class Store {
    mode = choose(initial);
}
export {};
