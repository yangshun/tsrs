// The same with an instance property.
declare function choose<T>(from: () => T): { fast: 1; slow: 2 };
type AB = Store & { mode: 1 };
const first: 5 = (null! as AB).mode;
const second: 6 = (null! as AB).mode;
class Store {
    mode = choose(() => (null! as AB).mode);
}
export {};
