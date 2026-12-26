import "./property-report";
export type Named = { [k: string]: typeof first | 1; x: 1 };
export declare const named: Named;
export const first = named.x;
