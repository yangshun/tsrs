import { scan } from "./scan";
declare function show(width: number): string;
export function summary() {
  return show(scan(4));
}
