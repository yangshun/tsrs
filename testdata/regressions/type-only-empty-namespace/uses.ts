// `typeof Empty & string` is `string` once the members of the namespace have been asked for: it has none.
import { total } from "./total";
import type { Same, Tagged } from "./empty";
export const n: number = total.v;
export const same: Same<Tagged, string> = true;
export const start = 1;
