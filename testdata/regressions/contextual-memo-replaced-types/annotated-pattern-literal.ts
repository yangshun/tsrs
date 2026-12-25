// As above, but here the literal must not widen to `string`.
declare function from<T>(make: () => T): () => "fast";
declare const store: Store;
function initial() {
    const { mode = () => "fast" }: Store = store;
    return mode;
}
class Store {
    mode = from(initial);
}
export {};
