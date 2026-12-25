// The type of N, an anonymous type, is still being computed when keyof M is asked for the first time: that answer must
// not be used for the other members of U.
type M = { [K in "a" as `x${K & typeof N}`]: 1 };
interface I1 { p1: 1 }
interface I2 { p2: 1 }
interface I3 { p3: 1 }
interface I4 { p4: 1 }
type U = (I1 & M) | (I2 & M) | (I3 & M) | (I4 & M);
const N = { a: (k: keyof U) => k };
declare const u: U;
N;
u;
export {};
