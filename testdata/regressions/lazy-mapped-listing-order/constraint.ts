// tsgo lists the members of each constituent of an intersection to see whether it is never. What that resolves on the way
// decides where a circle is entered. --fast read the names of a mapped type without its members, in another order, and
// printed one error more than tsgo in each of these files.
type Opt<T> = { [K in keyof T]?: T[K] };
interface A extends Readonly<Omit<T2, "d" | "a">> {}
interface G<T> { d: T }
type T2 = G<string> & Opt<Partial<A>>;
export {};
