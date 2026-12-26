// In a circle of variables at a loop each one gets the type that the first question for one of them leads to. The argument in
// loop-report.ts asks for `second` first. The types of a switch's clauses are kept, and so is the effect of a call.
import "./loop-report"; // which is checked after loop-uses.ts and before this file
declare function choose(x: "a" | boolean): "b";
declare function choose(x: string | boolean): "a";
declare function touch(x: unknown): "a" | "b";
let limit: "a" | "b" = "a", value = touch(0), kept: "a" | "b" | boolean = true;
while (touch(kept)) {
  switch (value) {
    case limit: kept = value;
  }
  limit = choose(kept);
}
export const second = kept, first = limit;
