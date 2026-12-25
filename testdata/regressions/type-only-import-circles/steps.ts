import { total } from "./total";
type State = "idle" | "busy" | "done";
declare function step(s: State): boolean;
export function run(limit: number) {
  let state: State = "idle", before: State = "busy";
  while (limit-- > 0) {
    if (step(total.length > 0 ? state : before)) before = state; else state = before;
    if (step(before)) state = "done";
  }
  if (before === "done") step(before);
  return before;
}
