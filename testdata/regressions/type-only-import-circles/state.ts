import { title } from "./title";
export type State = "idle" | "busy" | "done";
declare function step(s: State): boolean;
const text = title()[0];
let current: State = "idle", before: State = "busy";
for (const ch of text) {
  if (step(current)) before = current; else current = before;
  if (step(before)) current = "done";
}
if (before === "done") step(before);
export const state = before;
