// The type of m is resolved while the variances of H are measured, before those of G. During a measurement of G it
// would be "yes", and that answer would be kept.
import { G, H } from "./kept-lib";
declare let h1: H<any, 1>;
declare let h2: H<string, 1>;
h2 = h1;
declare let g1: G<1>;
declare let g2: G<number>;
g2 = g1;
const m: "no" = h1.m;
