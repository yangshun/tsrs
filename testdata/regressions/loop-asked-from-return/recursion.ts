// Whether the first `switch` ends is asked while the same is being found out, and settled as no: nothing is circular then.
// The call of `f` is the callee of its own argument, so leaving out `x` found a circle that tsgo does not report.
declare function die(): never;
export function f(x: number) { switch (f(x - 1)) { case 1: die(); } switch (f(x)) { case 1: return 1; } }
export function g(x: number) { switch (g(7)) { case 1: die(); } switch (g(x)) { case 1: return 1; } }
