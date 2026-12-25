// A static private name is not required of the check type.
class Base { static #count = 0; static create() { return Base.#count; } id = 1; }
class Sub extends Base { name = 'x'; }
type IsBase<T> = T extends typeof Base ? InstanceType<T> : never;
export const s: IsBase<typeof Sub> = new Sub();
declare function make<T>(c: T, use: (x: IsBase<T>) => void): void;
make(Sub, (x) => x.name.length);
