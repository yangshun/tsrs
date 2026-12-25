// `keyof` of `Renamed<Big>` instantiates the `as` clause for each of the 1580 keys at every request, and `All<Big>`
// asks once for every key. 1580 keys reach the limit of 5M instantiations; one key fewer does not.
type Digit = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9;
type Keys =
  | `k${Digit}${Digit}${Digit}`
  | `h${0 | 1 | 2 | 3 | 4}${Digit}${Digit}`
  | `t${0 | 1 | 2 | 3 | 4 | 5 | 6 | 7}${Digit}`;
type Big = { [K in Keys]: 0 };
type Renamed<T> = { [K in keyof T as K extends "h000" ? never : `x_${K & string}`]: T[K] };
type Has<T, N extends keyof T> = N extends keyof Renamed<T> ? 1 : 0;
type All<T> = { [N in keyof T]: Has<T, N> };
declare const all: All<Big>;
declare function take<T>(x: T): T[keyof T];
export const picked: 2 = take(all);
