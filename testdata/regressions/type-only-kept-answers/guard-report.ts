import { second } from "./guard";
import "./guard-uses";
declare function report(x: unknown): string;
export const table = { r: report(second) };
