import { phases } from "./phases";
declare function size(items: Iterable<unknown>): number;
export function count(limit: number) { return size(phases(limit)); }
