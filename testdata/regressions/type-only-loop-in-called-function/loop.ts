// A function that is called where it is written belongs to the control flow around it, with its loop.
import { texts } from "./texts";
type State = "idle" | "busy" | "done";
declare function step(s: State): boolean;
let limit = 3;
let state: State = "idle";
let before: State = "busy";
((): void => {
  while (limit-- > 0) {
    if (step(state)) before = state;
    else state = before;
    if (step(before)) state = "done";
  }
})();
export const n = texts.length;
if (step(state)) step(state);
export const isDone = before === "done";
export const last = before;
