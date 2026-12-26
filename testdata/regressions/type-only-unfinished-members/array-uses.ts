import { Boxes } from "./array";
import { table } from "./array-report";
import { none } from "./help";
export const r = table;
export const one = none as Boxes<[1]>;
export const length: number = (none as Boxes<any>).length;
