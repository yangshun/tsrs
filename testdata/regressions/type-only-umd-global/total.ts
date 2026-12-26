// `Names` is the module names.d.ts, which this file does not import. It leads back to the loop in run.ts.
import "./run";
declare function g(x: unknown): number;
export const total = { v: g(Names.r) };
