// A back edge is evaluated with a cache of expression types of its own. What a walk recorded at a shared node below it must
// not be stored in the memo after the outer cache is back.
type State = "string" | "comment" | "esc";
export function s1(input: string) { let a: State = "string"; let b: State = "comment"; for (const ch of input) { if (ch === "'") {} else { a = a; if (b !== "comment") [] = b } if (a === a) b = a; switch (b) { case "comment": a = b } } }
export const shown: string = s1("");
