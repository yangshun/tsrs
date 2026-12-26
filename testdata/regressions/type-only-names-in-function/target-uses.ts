// The type of `F` depends on itself through `new.target`, that of `f` through what its signature takes from its body, and that
// of `table` through a key in another file. Nobody can leave out the arguments of the calls of `g` there.
import { F } from "./target";
export const x = F().v;
