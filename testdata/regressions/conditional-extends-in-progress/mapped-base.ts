export declare const m: M;
type Keys<T> = T extends I ? 'a' : 'b';
type M = { [P in Keys<I>]: 1 };
interface I extends M { z: 1 }
declare const i: I;
export const n: 1 = i.a;
