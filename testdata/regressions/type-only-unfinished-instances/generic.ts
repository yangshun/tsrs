// Each of these instances is kept, whoever asks for it first. The argument in each of the *-report.ts files asks for one
// before anybody asks for the members of `Named`. While those are being resolved `Named["y"]` is not known yet.
export type Get<T extends { y: unknown }> = T["y"];
export type GetIf<T extends { y: unknown }> = 1 extends 1 ? T["y"] : 1;
export type GetDefault<T extends { y: unknown }, Y extends T["y"] = T["y"]> = Y;
export declare function report(x: unknown): 1;
