// Two functions that call each other in arguments are circular, though the arguments cannot change their types. `--fast`
// leaves such arguments out only for questions from files that the declaration's file does not import (typeonly.rs).
declare function wrap(get: () => unknown): number;

export function one(n: number) {
  return wrap(() => two(n));
}
export function two(n: number) {
  return wrap(() => one(n));
}
const n1: string = one(1);
