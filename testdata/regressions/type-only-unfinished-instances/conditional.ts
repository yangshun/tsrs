import { GetIf } from "./generic";
import "./conditional-report";
export type Named = { [k: string]: GetIf<Named> | 1; y: 1 };
export declare const named: Named;
