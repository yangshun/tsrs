// While the outer loop is evaluated again, its last evaluation replaces the type that is kept for `b` at the inner loop. A walk
// that has recorded the replaced one at a shared node goes on with it, and must not store what it finds in the memo.
type State = "text" | "string" | "comment" | "esc"; type Tok = { k: "num" } | { k: "id" };
declare function nt(): Tok | null; declare function log(x: unknown): void;
export function s2(input: string) {
  let a: State = "comment"; let b: State = "text"; let c: State = "esc"; let t: Tok | null = nt();
  if (input === "") return "";
  do {
    if (input === "'") {} else { [a, b] = [b, a]; if (a === "comment") continue; }
    switch (a) { case "string": a = c; }
    for (const z of input) {}
    if (t?.k === "num") {} else if (a) {} else if (b === "string" && c !== "comment") {} else c = b;
    if (c !== "string") {}
    if (t) {} else a = "string";
  } while (t?.k === "id");
  return c;
}
export const shown: never = s2("");
