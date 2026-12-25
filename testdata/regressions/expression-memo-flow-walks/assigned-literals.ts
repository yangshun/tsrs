// `v` is assigned one object literal, so every reference to it has the same type.
export function shorthand(n: number, k: "x" | "y") {
  let v;
  v = { n };
  return { x: v, y: v }[k].missing;
}
declare function fn(): void;
declare enum E { A = 1 }
export function f(k: "x" | "y") {
  let v;
  v = { fn };
  const m = { x: v, y: v };
  return m[k].missing;
}
export function g(k: "x" | "y") {
  let v;
  v = { e: E.A };
  const m = { x: v, y: v };
  return m[k].missing;
}
export function h(k: "x" | "y") {
  let v;
  v = { n: 1 };
  const m = { x: v, y: v };
  return m[k].missing;
}
