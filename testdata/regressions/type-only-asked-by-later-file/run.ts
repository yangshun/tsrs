type State = "idle" | "busy" | "done";
declare function step(s: State): boolean;
declare function str(x: unknown): string;
export function run(limit: number) {
  let state: State = "idle";
  let before: State = "busy";
  while (limit-- > 0) {
    if (step(state)) before = state;
    else state = before;
    if (step(before)) state = "done";
  }
  return before;
}
export function report() {
  const state = run(1); // read by the argument
  return { text: str(state) };
}
// Go checks the loop before it needs the type of `run`.
export const bad: never = run(3);
