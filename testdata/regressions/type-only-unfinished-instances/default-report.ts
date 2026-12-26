import { Named } from "./default";
import "./default-uses";
import { GetDefault, report } from "./generic";
export const table = { r: report(null! as GetDefault<Named>) };
