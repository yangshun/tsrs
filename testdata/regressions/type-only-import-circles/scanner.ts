import { Options } from "./options";
export type State = "text" | "string" | "comment";
declare function step(state: State): boolean;
export class Scanner {
  scan() {
    let state: State = "text", saved: State = "text";
    const width = new Options().width[0];
    for (let i = 0; i < width; i++) {
      if (state === "comment") { if (step(state)) state = saved; }
      else { saved = state; state = state === "string" ? "text" : "comment"; }
      if (step(saved)) state = "string";
    }
    if (saved === "string") step(state);
    return saved;
  }
}
