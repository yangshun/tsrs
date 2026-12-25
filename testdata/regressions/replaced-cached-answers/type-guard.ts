// The type of the called type guard comes back to the call, which is no type guard for that moment.
declare function guard<A, B, C>(a: () => A, b: () => B, c: () => C): (x: unknown) => x is string;
function main(v: string | number) {
  function early() { return z; }
  const q = early();
  const isStr = guard(() => w, () => u, () => t);
  if (isStr(v)) { return; }
  const z = v;
  const w = v;
  const u = v;
  const t = v;
  const s: number = v;
  return [s, q];
}

export { main };
