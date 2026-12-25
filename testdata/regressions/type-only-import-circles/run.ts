import { texts } from "./texts";
export type State = "idle" | "busy" | "done";
declare function step(s: State): boolean;
export function run(limit: number) {
  let state: State = "idle";
  let before: State = "busy";
  const most = texts.length;
  while (limit-- > most) {
    if (step(state)) before = state;
    else state = before;
    if (step(before)) state = "done";
  }
  if (before === "done") step(before);
  return before;
}
