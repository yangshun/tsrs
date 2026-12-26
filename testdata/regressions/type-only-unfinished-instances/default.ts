import { GetDefault } from "./generic";
import "./default-report";
export type Named = { [k: string]: GetDefault<Named> | 1; y: 1 };
export declare const named: Named;
