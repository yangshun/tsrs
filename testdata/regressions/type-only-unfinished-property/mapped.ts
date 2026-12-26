import "./mapped-report";
export type Named = { [P in "a" | "b" as P extends typeof first ? P : "c"]: 1 };
export declare const named: Named;
export const first = named.a;
