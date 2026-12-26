export type State = "idle" | "busy" | "done";
declare function step(s: State): boolean;
declare let limit: number;
let state: State = "idle";
let before: State = "busy";
while (limit-- > 0) {
  if (step(state)) before = state;
  else state = before;
  if (step(before)) state = "done";
}
export const first = state;
export const second = before;
