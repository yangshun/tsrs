import { g } from "./g";
import * as ns from "./namespace";
import { exported } from "./barrel";
export const renamed = { q: g(ns.other) };
export { renamed as other };
export const spread = { q: g({ ...ns }) };
export const comment = { q: g(ns/* a comment */.comment) };
export const barrel = { q: g(exported.barrel) };
export const importType = { q: g(null! as typeof import("./namespace").importType) };
export const importCall = { q: g(import("./namespace").then((m) => m.importCall)) };
namespace N { export const v = { q: g(A.v) }; export const w = { q: g(W) }; }
import A = N;
import W = N.w;
export const n = [N.v, N.w];
