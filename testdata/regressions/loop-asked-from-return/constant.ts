// The argument of `report` asks for the return type of `run` before the loop is checked: a call whose arguments were left
// out is checked in full before the next statement.
type State = "idle" | "busy" | "done";
declare function step(s: State): boolean;
declare function report(s: State): string;
export const texts = [report(run(3))];
export function run(limit: number) {
  let state: State = "idle";
  let before: State = "busy";
  while (limit-- > 0) {
    if (step(state)) before = state;
    else state = before;
    if (step(before)) state = "done";
  }
  if (before === "done") step(before);
  return before;
}
