// `--fast` finds the type of a declaration without a look at arguments that cannot change it (typeonly.rs). An argument
// that comes back to the declaration through another one makes both circular for tsgo, but not for `--fast`.
declare function wrap(get: () => unknown): number;

export function one(n: number) {
  return wrap(() => two(n));
}
export function two(n: number) {
  return wrap(() => one(n));
}
const n1: string = one(1);
