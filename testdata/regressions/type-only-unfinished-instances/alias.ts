import { Get } from "./generic";
import "./alias-report";
export type Named = { [k: string]: Get<Named> | 1; y: 1 };
export declare const named: Named;
