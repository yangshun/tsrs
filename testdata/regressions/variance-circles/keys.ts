// An error: U is contravariant. Without the circle through D's first type parameter, whose arguments are identical
// here, U is also unmeasurable, and a structural comparison finds no difference.
import { B } from "./keys-lib";
declare let b1: B<{ a: 1 }, string>;
declare let b2: B<{ a: 2 }, string>;
b1 = b2;
