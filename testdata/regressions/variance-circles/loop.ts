// The measurement starts again at the generic of the circle that is declared first. Doing that for single type
// parameters does not end here.
import { A } from "./loop-lib";
declare let a1: A<1, string>;
declare let a2: A<2, string>;
a1 = a2;
