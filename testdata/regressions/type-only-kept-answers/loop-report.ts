import { second } from "./loop";
import "./loop-uses";
declare function report(x: unknown): string;
export const table = { r: report(second) };
