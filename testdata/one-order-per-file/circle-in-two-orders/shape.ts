import { Table } from "./map";
import { value } from "./value";
export type Paths<T> = { [K in keyof T]: K | Paths<T[K]> }[keyof T];
export type Shape = { entry: Table["z"]; [k: string]: Paths<Values> };
export type Values = { [k: string]: typeof value };
export declare const table: Table;
export const other: typeof value = null! as Values;
