// The contextual type of a property is read through a union while the property of one constituent is `any` for the
// moment, and again when its type is known: the later answer must not be the earlier one.
declare function from<T>(make: () => T): () => number;
declare function same<T>(make: (value: T) => T): T;
type Union = Store | { size: () => number; other: 1 };
declare const store: Store;
declare const union: Union;
store.size;
function initial() {
    const { size = () => same((value) => "") }: Union = union;
    return size;
}
class Store {
    size = from(initial);
}
const later: Union[] = [{ size: () => same((value) => "") }, { size: () => same((value) => ""), other: 1 }];
export {};
