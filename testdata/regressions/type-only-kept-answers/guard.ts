import "./guard-report";
type Guard = { (x: string | number): x is string; tag: "guard" };
type Plain = { (x: string | number): boolean; tag: "plain" };
declare const guard: Guard;
declare function choose(x: string | boolean): Plain;
declare function choose(x: string | number | boolean): Guard;
declare function next(): string | number;
declare function touch(x: unknown): boolean;
let check: Guard | Plain = guard, value = next(), kept: string | number | boolean = true;
while (touch(kept)) {
  if (check(value)) kept = value;
  check = choose(kept);
}
export const second = kept, first = check.tag;
