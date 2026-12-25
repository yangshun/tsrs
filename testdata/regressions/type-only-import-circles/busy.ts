// With several checkers another one has the type of `first` before this one comes to `run`: the type of `busy` takes a while.
import { first } from "./first";
type Count<N, T extends 0[] = []> = T["length"] extends N ? T["length"] : Count<N, [...T, 0]>;
type Lengths<T extends number[]> = { [I in keyof T]: Count<T[I]> };
export const busy: Lengths<[
  900, 901, 902, 903, 904, 905, 906, 907, 908, 909, 910, 911, 912, 913, 914, 915, 916, 917, 918, 919,
  920, 921, 922, 923, 924, 925, 926, 927, 928, 929, 930, 931, 932, 933, 934, 935, 936, 937, 938, 939
]> = null!;
export type State = "idle" | "busy" | "done";
declare function step(s: State): boolean;
export function run(limit: number) {
  let state: State = "idle";
  let before: State = "busy";
  const most = first.length;
  while (limit-- > most) {
    if (step(state)) before = state;
    else state = before;
    if (step(before)) state = "done";
  }
  if (before === "done") step(before);
  return before;
}
