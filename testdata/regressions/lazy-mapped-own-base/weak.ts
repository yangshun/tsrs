// The first question about the mapped type is whether it has only optional properties.
import { f2 } from "./lib";
declare const a: { own: 1 };
f2(a);
declare const b: { other: 1 };
f2(b);
