// The contextual type of the default of `size` is asked for outside every contextual check, once while `size` is `any`
// for the moment and again when its type is known: the error in the default must not get lost.
declare function from<T>(make: () => T): () => number;
declare function same<T>(make: (value: T) => T): T;
declare const store: Store;
store.size;
function initial() {
    const { size = () => same((value) => "") }: Store = store;
    return size;
}
class Store {
    size = from(initial);
}
export {};
