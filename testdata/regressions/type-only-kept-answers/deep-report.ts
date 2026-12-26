import { box } from "./deep";
import "./deep-uses";
declare function report(x: unknown): string;
export const table = { r: report(box.some(null!)) };
