import { none } from "./help";
import { Conditional, HasXToo, IsWanted, Unwanted } from "./keys";
import { table } from "./keys-report";
export const r = table;
export const one = (none as Conditional).x, two = (none as Unwanted).x;
export const hasX: HasXToo<Conditional> = "yes";
export const isWanted: IsWanted<Unwanted> = "no";
