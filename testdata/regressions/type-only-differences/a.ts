// `--fast` finds the type of a declaration without a look at arguments that cannot change it (typeonly.rs). Where tsgo
// does look, and reports something because of it, the two differ.
declare function wrap(get: () => unknown): number;
declare function named<T, U = T[]>(value: string): U;

// These two name each other, but only in an argument: circular for tsgo, not for `--fast`.
export function one(n: number) {
  return wrap(() => two(n));
}
export function two(n: number) {
  return wrap(() => one(n));
}
const n1: string = one(1);

// tsgo does not fill in the type arguments of a missing one's default when the call has an error.
export const value = { rows: named<string>(1) };
const v1: string = value;
