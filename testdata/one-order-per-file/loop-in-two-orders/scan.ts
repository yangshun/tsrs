import { summary } from "./report";
type State = "text" | "string" | "comment";
declare function next(state: State): boolean;
declare function log(value: unknown): string;
export function scan(limit: number) {
  let state: State = "text", saved: State = "string";
  while (limit-- > 1) {
    if (next(state)) saved = state;
    else state = saved;
    if (next(saved)) state = "comment";
  }
  return [saved, state] as const;
}
export const lines = [log(summary())];
