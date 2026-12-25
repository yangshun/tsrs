// The files use*.ts ask for the return types below while the checker of this file is busy with `busy`, so with several
// checkers it finds them in the store of shared results (crates/tsrs_checker/src/sharedresults.rs). It has to infer them
// all the same: the early `return` makes Go ask for `saved` at the last `return` before the loop is checked, and at the loop
// the first answer stays (testdata/regressions/loop-asked-from-return). Otherwise the last `if` has a false TS2367.
type Count<N, T extends 0[] = []> = T["length"] extends N ? T["length"] : Count<N, [...T, 0]>;
type Lengths<T extends number[]> = { [I in keyof T]: Count<T[I]> };
export const busy: Lengths<[900, 901, 902, 903, 904, 905, 906, 907, 908, 909, 910, 911, 912, 913, 914, 915, 916, 917, 918, 919, 920, 921, 922, 923, 924, 925, 926, 927, 928, 929, 930, 931, 932, 933, 934, 935, 936, 937, 938, 939]> = [900, 901, 902, 903, 904, 905, 906, 907, 908, 909, 910, 911, 912, 913, 914, 915, 916, 917, 918, 919, 920, 921, 922, 923, 924, 925, 926, 927, 928, 929, 930, 931, 932, 933, 934, 935, 936, 937, 938, 939];
type State = "text" | "string" | "comment";
declare function finish(saved: State, state: State): string;
export function scan(input: string) {
  if (input === "") return "";
  let state: State = "text", saved: State = "text";
  for (const ch of input) {
    if (state === "comment") { if (ch === "\n") state = saved; }
    else if (ch === "#") { saved = state; state = "comment"; }
    else if (ch === '"') state = state === "string" ? "text" : "string";
  }
  if (saved === "string") state = saved;
  return finish(saved, state);
}
export const scanArrow = (input: string) => {
  if (input === "") return "";
  let state: State = "text", saved: State = "text";
  for (const ch of input) {
    if (state === "comment") { if (ch === "\n") state = saved; }
    else if (ch === "#") { saved = state; state = "comment"; }
    else if (ch === '"') state = state === "string" ? "text" : "string";
  }
  if (saved === "string") state = saved;
  return finish(saved, state);
}
export class Scanner {
  scan(input: string) {
  if (input === "") return "";
  let state: State = "text", saved: State = "text";
  for (const ch of input) {
    if (state === "comment") { if (ch === "\n") state = saved; }
    else if (ch === "#") { saved = state; state = "comment"; }
    else if (ch === '"') state = state === "string" ? "text" : "string";
  }
  if (saved === "string") state = saved;
  return finish(saved, state);
}
  get length() {
    let state: State = "text", saved: State = "text";
    while (finish(state, state)) {
      if (state === "comment") state = saved;
      else { saved = state; state = state === "string" ? "text" : state === "text" ? "comment" : "string"; }
    }
    if (saved === "string") state = saved;
    return finish(saved, state).length;
  }
}
