// Whether the initializer of `x` contains undefined is not cached when asking for it goes in a circle.
const early = f();
function f(x: string | undefined = g(), g = () => { const y = x; return typeof y; }) {
  let z: string | undefined;
  z = x;
  if (early.length === 1) { return []; }
  if (early.length === 2) { return []; }
  const n: number = z;
  return [g, z];
}
export {};
