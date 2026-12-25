import { count } from "./count";
export type Phase = "wait" | "work" | "stop";
declare function next(phase: Phase): boolean;
export function* phases(limit: number) {
  let phase: Phase = "wait", old: Phase = "work";
  const n = count(limit);
  while (limit-- > n) {
    if (next(phase)) old = phase; else phase = old;
    if (next(old)) phase = "stop";
  }
  if (old === "stop") next(old);
  yield old;
}
