// The name of a member of `Holder` comes from another member. While it is being computed the class has no members yet.
import { total } from "./total";
import { Holder } from "./holder";
export const n: number = total.v;
export const t: never = Holder.size;
export const start = 1;
