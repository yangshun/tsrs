// The first question about the mapped type is for a member.
import { c, f } from "./lib";
c.own;
f({ own: 1 });
export const q: 1 | undefined = c.own;
