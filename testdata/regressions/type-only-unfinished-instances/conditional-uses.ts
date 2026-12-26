import { Named, named } from "./conditional";
import { table } from "./conditional-report";
import { GetIf } from "./generic";
export const r = table;
export const x = named.other;
export const y: 2 = null! as GetIf<Named>;
