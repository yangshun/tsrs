// The last assignment is an error, because B is measured at the first one, before G.
import { G, H } from "./order-lib";
declare let h0: H<number, string>;
declare let h1: H<1, string>;
declare let h3: H<1, number>;
h0 = h1;
declare let g0: G<number>;
declare let g1: G<1>;
g0 = g1;
h1 = h3;
