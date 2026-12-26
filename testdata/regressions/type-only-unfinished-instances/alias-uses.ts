import { Named, named } from "./alias";
import { table } from "./alias-report";
import { Get } from "./generic";
export const r = table;
export const x = named.other;
export const y: 2 = null! as Get<Named>;
