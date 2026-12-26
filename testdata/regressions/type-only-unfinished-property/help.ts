// The type of `first` is found in `Named`, whose members need it. The argument in each of the *-report.ts files asks for
// `first` before anybody asks for the members of `Named`. While those are being resolved `Named` has no property.
export declare function report(x: unknown): 1;
