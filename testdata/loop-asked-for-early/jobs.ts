import * as all from "./all";
import { build, wait } from "./report";
import { text } from "./types";
export namespace first {
  export const labels = [text(all.done.last.states)];
}
export namespace second {
  export const labels = [text(build())];
}
export function start() {
  const waited = wait();
  return { label: text(second.labels) };
}
