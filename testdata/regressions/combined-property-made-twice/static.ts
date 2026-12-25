// Testing whether `AB` is never reads the type of `Store.mode`, whose initializer asks for `mode` of `AB`: that property is replaced.
declare function choose<T>(from: () => T): { fast: 1; slow: 2 };
type AB = typeof Store & { mode: 1 };
const first: 5 = (null! as AB).mode;
const second: 6 = (null! as AB).mode;
class Store {
    static mode = choose(() => (null! as AB).mode);
}
export {};
