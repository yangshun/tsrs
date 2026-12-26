import "./return-uses";
declare function g(x: unknown): number;
function f(): typeof local {
  const local = [table];
  return local;
}
export const table = { v: g(f()) };
