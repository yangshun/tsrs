// The loop is at the top of the module.
type State = "idle" | "busy" | "done";
declare function step(s: State): boolean;
declare function report(s: State): string;
export function show() { return result[0].length; }
let state: State = "idle";
let before: State = "busy";
for (const n of [1, 2, 3]) {
  if (step(state)) before = state;
  else state = before;
  if (step(before)) state = "done";
}
if (before === "done") step(before);
export const result = [report(before)];
