// `kind` is asked about while it is being found out whether it is a discriminant.
declare function pick<A>(a: () => A): "p";
function main() {
  function early() { return z; }
  const q = early();
  const u = null! as U;
  if (u.kind !== "a") { return; }
  const z = u;
  const w = u;
  const key = pick(() => w);
  const s: string = u.v;
  return [s, q];
  type U = { kind: "a"; v: string } | { kind: { [K in "p" as [typeof key] extends [never] ? never : K]: 1 }; v: number };
}

export { main };
