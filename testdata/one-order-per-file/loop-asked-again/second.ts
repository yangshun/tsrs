import { first } from "./first";
type State = "idle" | "busy" | "done";
declare function step(state: State): boolean;
export function second(limit: number) {
  let state: State = "idle", last: State = "busy";
  while (limit-- > 0) {
    try { if (step(state)) last = state; }
    finally { state = last; if (step(last)) state = "done"; }
  }
  if (last === "done") step(last);
  return last;
}
export const kind: "none" = first(4);
