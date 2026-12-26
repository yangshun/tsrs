import "./target-uses";
declare function g(x: unknown): number;
export function F() {
  return { v: g(new.target!()) };
}
