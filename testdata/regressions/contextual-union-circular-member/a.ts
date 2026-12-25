// The type of `w` needs `Uni`, whose member `c` needs the base type of `J`, which needs the type of `w`. The circle is found
// when `undefined` is compared with `J<1>`, although `J<1>` can never accept it.
type Base = { c?: J<string> };
type Uni =
  | { type: string; c?: "" }
  | (Base & { type: ""; c?: J<1> });
declare function mk(p: Uni): void;
mk({ type: "a" });
const w = { l: { g: () => {} } as Uni, k: null! as new <U>() => { u: U } };
class J<T> extends w.k<T> {}
