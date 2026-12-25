// `keyof` of `Renamed<Big>` instantiates the `as` clause for each of the 1579 keys at every request, and `All<Big>`
// asks once for every key. 1579 keys stay just under the limit of 5M instantiations; one more key reaches it.
type Digit = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9;
type Keys =
  | `k${Digit}${Digit}${Digit}`
  | `h${0 | 1 | 2 | 3 | 4}${Digit}${Digit}`
  | `t${0 | 1 | 2 | 3 | 4 | 5 | 6}${Digit}`
  | `u${0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8}`;
type Big = { [K in Keys]: 0 };
type Renamed<T> = { [K in keyof T as K extends "h000" ? never : `x_${K & string}`]: T[K] };
type Has<T, N extends keyof T> = N extends keyof Renamed<T> ? 1 : 0;
type All<T> = { [N in keyof T]: Has<T, N> };
declare const all: All<Big>;
declare function take<T>(x: T): T[keyof T];
export const picked: 2 = take(all);
