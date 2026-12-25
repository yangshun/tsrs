// `p` of the union is made twice: the initializer of `A.p` asks for it while its type is computed, and narrows by it.
declare function choose<T>(from: () => T): { fast: 1; slow: 2 };
declare const u: typeof A | typeof B;
u.p;
class A { static p = choose(() => typeof u.p === "object" ? [u, u, u, u < 1] : 0); static only: 1; }
class B { static p: "b"; }
export {};
