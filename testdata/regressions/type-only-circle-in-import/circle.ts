declare function choose(x: () => string): "first";
declare function choose(x: () => number): "second";
declare function size(x: unknown): number;
export const chosen = choose(make);
export function make() { return size(chosen); }
