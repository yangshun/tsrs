// The initializer of `A1.kind` narrows the union by `kind` while the key property of the union is looked for.
declare function choose<T>(from: () => T): "k1";
type U = typeof A0 | typeof A1 | typeof A2 | typeof A3 | typeof A4 | typeof A5 | typeof A6 | typeof A7 | typeof A8 | typeof A9;
declare const u: U;
({ kind: "k0" }) satisfies U;
class A0 { static kind: "k0"; }
class A1 { static kind = choose(() => u.kind === "k0" ? [u, u, u, u < 1] : 0); }
class A2 { static kind: "k2"; }
class A3 { static kind: "k3"; }
class A4 { static kind: "k4"; }
class A5 { static kind: "k5"; }
class A6 { static kind: "k6"; }
class A7 { static kind: "k7"; }
class A8 { static kind: "k8"; }
class A9 { static kind: "k9"; }
export {};
