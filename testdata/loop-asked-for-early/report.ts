import { last } from "./done";
import * as jobs from "./jobs";
import { count, text, type State } from "./types";
export function build() {
  const labels = jobs.second.labels;
  return { title: text(jobs.first.labels) };
}
export function wait(): string {
  let state: State = "idle";
  while (count(last.states) > 1) state = "busy";
  return text(state);
}
