import * as jobs from "./jobs";
import { count, step, type State } from "./types";
export function size() {
  const found = count(jobs.second.labels);
}
export function scan(limit: number) {
  let state: State = "idle";
  let before: State = "busy";
  while (limit-- > 1) {
    if (step(state)) before = state;
    else state = before;
    if (step(before)) state = "done";
  }
  if (before === "done") step(before);
  return before;
}
