// Function bodies checked between two statements, and nodes before and after the end of a path: a node found reachable
// must not make a later, unreachable one reachable.
declare function use(...args: unknown[]): void;
declare function fail(): never;
type K = "a" | "b";

export const first = (x: number) => { if (x) { return 1; } return "s"; };
use(first(1));
export const second = (k: K) => { switch (k) { case "a": return first(1); case "b": return 2; } };
use(second("a"));
export function stops(k: K) {
  const inner = () => { fail(); use(1); };
  use(inner);
  switch (k) { case "a": return 1; case "b": return 2; }
  use(k);
}
export function loops(k: K) {
  while (true) { const f = () => { use(k); return; use(k); }; f(); if (k === "a") { break; } }
  use(k);
  for (;;) { use(k); }
  use(k);
}
export function tries(k: K) {
  try { use(() => { throw k; }); return 1; } catch { fail(); } finally { use(k); }
  use(k);
}
export function missing(k: K) {
  if (k === "a") { return [1].map((x) => { if (x) { return x; } }); }
}
use(stops("a"), loops("a"), tries("a"), missing("a"));
{ const last = () => { fail(); }; last(); }
fail();
use(first(2));
export const after = () => { use(1); };
