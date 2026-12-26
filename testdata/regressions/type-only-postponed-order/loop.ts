import { start } from "./start";
type State = "idle" | "busy" | "done";
declare function step(s: State): boolean;
export class Machine {
  state;
  before;
  constructor(limit: number) {
    this.state = "idle" as State;
    this.before = "busy" as State;
    let state: State = "idle";
    let before: State = "busy";
    while (limit-- > 0) {
      if (step(state)) before = state;
      else state = before;
      if (step(before)) state = "done";
    }
    this.state = state;
    this.before = before;
  }
}
export const t: never = new Machine(start).before;
