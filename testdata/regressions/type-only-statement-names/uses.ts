import * as values from "./values";
import { narrowed } from "./flow";
export const used = [
  values.star.v, values.Outer.nested.v, values.param.v, values.assigned.v, values.shadowed.v, new values.Self().a.v,
  values.merged.v, narrowed.v,
];
export const other = 1;
