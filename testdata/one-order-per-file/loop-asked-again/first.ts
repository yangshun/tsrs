import { second } from "./second";
type State = "idle" | "busy" | "done";
declare function step(state: State): boolean;
export function first(limit: number) {
  let state: State = "idle", last: State = "busy";
  while (limit-- > 0) {
    try { if (step(state)) last = state; }
    finally { state = last; if (step(last)) state = "done"; }
  }
  if (last === "done") step(last);
  return last;
}
export const kind: "none" = second(4);
