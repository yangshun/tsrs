// The members of a mapped type over an intersection: finding `size` in the intersection takes the types of the properties
// it combines, which come back to the mapped type. With --fast tsrs created the members again there and reported a circle.
declare function froms<T>(make: () => T): () => T;
declare const u0: U0;
class C0 { size = froms(() => { const l: U0 = { size: "a" }; return l; }); }
type U0 = Partial<({ [K in "size"]: C0[K] } & { size: () => void }) | {}>;

const size: 1 = new C0().size;
export {};
