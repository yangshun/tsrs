// What Go finds for a variable at a loop depends on where it is asked for first, and stays. Here `saved = state` and
// `state = saved`: if `state` is asked for first (by the first comparison in the loop), `saved` is computed while `state`
// is, and lacks "string". The early `return` makes Go infer the return type, so `finish(saved, state)` asks first. With
// --fast its arguments used to be left out while the return type was inferred, and the last `if` had a false TS2367.
// The other files have the same cause.
type State = "text" | "string" | "comment";
declare function finish(saved: State, state: State): string;
export function scan(input: string) {
  if (input === "") return "";
  let state: State = "text";
  let saved: State = "text";
  for (const ch of input) {
    if (state === "comment") {
      if (ch === "\n") state = saved;
    } else if (ch === "#") {
      saved = state;
      state = "comment";
    } else if (ch === '"') {
      state = state === "string" ? "text" : "string";
    }
  }
  if (saved === "string") state = saved;
  return finish(saved, state);
}
