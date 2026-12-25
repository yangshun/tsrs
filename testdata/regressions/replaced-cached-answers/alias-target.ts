import { probe, w } from "./alias";
probe;
declare function pick<T, A>(x: T, a: () => A): T;
enum E { A = "a" }
const v = pick(E, () => w);
export = v;
