import { none, report } from "./help";
import { Conditional, HasXToo, IsWanted, Unwanted } from "./keys";
import "./keys-uses";
export const table = { b: report(none as HasXToo<Conditional>), c: report(none as IsWanted<Unwanted>) };
