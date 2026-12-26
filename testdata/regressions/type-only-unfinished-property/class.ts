import "./class-report";
export type Named = { [k: string]: C["p"] | 1; x: 1 };
export declare const named: Named;
export class C { p = named.x; }
export declare const c: C;
