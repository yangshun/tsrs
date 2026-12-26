import { Named } from "./conditional";
import "./conditional-uses";
import { GetIf, report } from "./generic";
export const table = { r: report(null! as GetIf<Named>) };
