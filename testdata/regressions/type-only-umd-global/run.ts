import { total } from "./total";
total.v;
type State = "text" | "string" | "comment";
declare function finish(a: State, b: State): number;
export function run(input: string) {
  let state: State = "text", saved: State = "text";
  for (const ch of input) {
    if (state === "comment") { if (ch === "\n") state = saved; }
    else if (ch === "#") { saved = state; state = "comment"; }
    else if (ch === '"') state = state === "string" ? "text" : "string";
  }
  if (saved === "string") state = saved;
  return finish(saved, state);
}
