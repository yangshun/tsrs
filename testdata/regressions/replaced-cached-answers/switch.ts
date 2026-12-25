// The type of a case comes back to the switch, whose clause types are then stored twice.
declare function pick<A, B, C>(a: () => A, b: () => B, c: () => C): "a";
function main(y: "a" | "b" | "c") {
  function early() { return z; }
  const q = early();
  const one = pick(() => w, () => u, () => t);
  switch (y) {
    case one: return q;
    case "b": return q;
  }
  const z = y;
  const w = y;
  const u = y;
  const t = y;
  const s: "c" = y;
  return s;
}

export { main };
