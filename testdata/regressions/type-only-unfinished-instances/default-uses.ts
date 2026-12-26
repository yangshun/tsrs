import { Named, named } from "./default";
import { table } from "./default-report";
import { GetDefault } from "./generic";
export const r = table;
export const x = named.other;
export const y: 2 = null! as GetDefault<Named>;
