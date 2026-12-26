import "./keys-report";
interface WithX { x: 1 }
type Want = { [k: string]: 1 };
export type HasX<V> = V extends WithX ? 1 : 2;
export type HasXToo<V> = V extends WithX ? "yes" : "no";
export type IsWanted<V> = V extends Want ? "yes" : "no";
export type Conditional = { [k: string]: HasX<Conditional> | 1; x: 1 };
export type Unwanted = { [k: string]: IsWanted<Unwanted> | 2; x: 2 };
