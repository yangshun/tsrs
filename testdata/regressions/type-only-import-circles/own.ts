// The type of `before` at a call in its loop lacks what the loop assigns later. An argument that comes back to the function
// asks for it there, and tsgo keeps what that finds. In the file of the function, and in the files that import each other
// with it, `--fast` evaluates arguments when tsgo does (typeonly.rs); every function here ends with a comparison that was
// an error (TS2367) when they were left out.
export type State = "idle" | "busy" | "done";
declare function step(n: number, s: State): boolean;
declare function report(s: State): string;
export function inCondition(limit: number) {
  let state: State = "idle";
  let before: State = "busy";
  while (limit-- > 0) {
    if (step(texts.length, state)) before = state;
    else state = before;
    if (step(1, before)) state = "done";
  }
  if (before === "done") step(2, before);
  return before;
}
export const texts = [report(inCondition(3))];

interface Tree { text: string; items: Tree[] }
declare function wrap(items: unknown): Tree;
export function list(depth: number) {
  let mode: State = "idle", last: State = "busy";
  const items: Tree[] = [];
  while (depth > 0) {
    if (items.push(entry(depth - 1)) > 3 && step(1, mode)) last = mode;
    else mode = last;
    if (step(1, last)) mode = "done";
  }
  if (last === "done") step(2, last);
  return last;
}
function entry(depth: number) { return wrap(list(depth)); }
