import "./signature-report";
export type Named = { [k: string]: typeof first; x: 1 };
export declare const named: Named;
export let first = [named.x], second = "x" in named;
