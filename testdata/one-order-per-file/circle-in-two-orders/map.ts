import { Shape } from "./shape";
export type Table = { [k: string]: Shape["entry"] extends {} ? number : Table };
