// `keyof` over a cross product (A1 | ... | A150) & (B1 | ... | B150) of mapped types with an `as` clause.
type D = '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9';
type Keys = `k0${D}` | `k1${D}` | `k2${D}` | `k3${D}` | `k4${D}` | 'k50' | 'k51' | 'k52' | 'k53';
type Range = `0${D}${D}` | `10${D}` | `11${D}` | `12${D}` | `13${D}` | `14${D}`;
type Left<I> = I extends string ? { [K in Keys as K extends `${string}9` ? never : `l${K}`]: I } : never;
type Right<I> = I extends string ? { [K in Keys as K extends `${string}8` ? never : `r${K}`]: I } : never;
type Pad<K extends string> = { [P in K as P extends 'x' ? never : `p${P}`]: 1 };
type Cross = Left<Range> & Right<Range>;
type PadKeys = `e0${D}${D}${D}` | `e10${D}${D}` | `e11${D}${D}` | `e12${D}${D}` | `e13${D}${D}` | `e14${D}${D}` | `e15${D}${D}` | `e16${D}${D}` | `e17${D}${D}` | `e180${D}` | 'e1810' | 'e1811' | 'e1812' | 'e1813' | 'e1814' | 'e1815' | 'e1816' | 'e1817';
declare const key: keyof Cross | keyof Pad<PadKeys>;
export const s: string = key;
export const bad: number = key;
