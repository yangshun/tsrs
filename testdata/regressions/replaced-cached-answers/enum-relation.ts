// A comparison while the values of the enum members are computed fails; the last line compares the enums again to report it.
declare function choose<T>(from: () => T): 1;
declare const c: boolean;
namespace A { export enum E { X = "s", Y = choose(() => A.E.X === B.E.X), Z = "t" } }
namespace B { export enum E { X = "s", Y = 1, Z = "t" } }
declare const v: A.E.X | boolean;
if (c) { c; } else { c; }
if (c) { c; } else { c; }
var r = choose(() => v === B.E.X ? [v, v, v, v < 1] : 0);
const q: B.E.X = A.E.X;
export {};
