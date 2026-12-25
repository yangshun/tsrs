// The other way round: tsgo reports the comparison.
declare function c(): boolean;
declare function save(id: string | number): number;
declare function flag(on: boolean): number;
export function f<T extends string | number>(first: T | undefined, next: () => T) {
  if (first === undefined) return 0;
  let last: string | number | undefined = first;
  while (c()) { save(last); last = next(); }
  return flag(last === 3);
}
