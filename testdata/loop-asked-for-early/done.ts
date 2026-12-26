import * as all from "./all";
import { scan } from "./scan";
import { text } from "./types";
export namespace last {
  export const states = [text(all.scan.scan(2))];
}
export function repeat() {
  const state = scan(0);
  return { label: text(state) };
}
