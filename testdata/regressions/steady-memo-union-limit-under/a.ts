// `keyof` of a union of 20 renamed types instantiates the `as` clause for each of the 352 keys at every request, and `All<Big>`
// asks once for every key. 352 keys stay just under the limit of 5M instantiations; one more key reaches it.
type Digit = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9;
type Keys =
  | `h${0 | 1 | 2}${Digit}${Digit}`
  | `t${0 | 1 | 2 | 3 | 4}${Digit}`
  | `u${0 | 1}`;
type Big = { [K in Keys]: 0 };
type Renamed<T> = { [K in keyof T as K extends "h000" ? never : `x_${K & string}`]: T[K] };
type Index = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19;
type Parts = { [I in Index]: Renamed<Big & { [Q in `q${I}`]: I }> }[Index];
type Has<U, N> = N extends keyof U ? 1 : 0;
type All<T> = { [N in keyof T]: Has<Parts, N> };
declare const all: All<Big>;
declare function take<T>(x: T): T[keyof T];
export const picked: 2 = take(all);
