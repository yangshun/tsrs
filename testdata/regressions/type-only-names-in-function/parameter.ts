import "./parameter-uses";
declare function g(x: unknown): number;
export function f<T extends typeof local>(x: T) {
  const local = { v: g(x) };
  return local;
}
