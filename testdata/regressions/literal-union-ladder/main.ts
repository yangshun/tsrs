// Narrowing a union by a literal that it does not have any more, or has in another form.
type S = { kind: "a"; a: 1 } | { kind: "b"; b: 1 } | { kind: "c"; c: 1 } | { kind: 1; n: 1 } | { kind: 1n; big: 1 };
declare const c: boolean;
enum E { A = "a", B = "b" } enum F { A = 1, B = 2 } enum G { A = 1, B = 2 }

export function ladder(s: S) {
  if (s.kind === "a") { const r: 0 = s; return s.a; }
  if (s.kind === "a") { const r: 0 = s; }
  if (s.kind === "b") { const r: 0 = s; return s.b; }
  const r1: 0 = s.kind;
  if (s.kind === 1n) { const r: 0 = s; return s.big; }
  if (s.kind !== "c") { const r: 0 = s; return s.n; }
  const r2: 0 = s.kind;
  return s.c;
}
export function fresh() {
  const u = c ? "a" : c ? "b" : "c", n = c ? 1 : c ? 2 : 3;
  if (u !== "a") { const r: 0 = u; if (u !== "a") { const q: 0 = u; } if (u !== "b") { const q: 0 = u; } }
  if (u === "a" as "a") { const r: 0 = u; }
  if (n !== 1) { const r: 0 = n; if (n === 1) { const q: 0 = n; } if (n === 2) { const q: 0 = n; } }
  if (n == 2) { const r: 0 = n; } else { const r: 0 = n; }
}
export function numbers(n: 0 | -0 | 1 | 2 | typeof NaN, b: 1n | 2n | -1n) {
  if (n !== 0) { const r: 0 = n; }
  if (b !== 1n) { const r: "x" = b; if (b !== 1n) { const q: "x" = b; } }
  if (b === -1n) { const r: "x" = b; }
}
export function enums(e: E | "a" | "c", f: F | 1 | 3, g: F | G) {
  if (e === "a") { const r: 0 = e; } else { const r: 0 = e; }
  if (e === E.A) { const r: 0 = e; } else { const r: 0 = e; }
  if (f === 1) { const r: "x" = f; } else { const r: "x" = f; }
  if (f === F.A) { const r: "x" = f; } else { const r: "x" = f; }
  if (g === G.A) { const r: "x" = g; } else { const r: "x" = g; }
}
export function mixed<T extends "a" | "b">(t: T, x: "a" | "b" | string[] | null, y: ("a" & { tag: 1 }) | "a" | "b", z: `a${string}` | "b") {
  if (t !== "a") { const r: 0 = t; if (t !== "a") { const q: 0 = t; } }
  if (x !== "a") { const r: 0 = x; if (x === "a") { const q: 0 = x; } }
  if (y !== "a") { const r: 0 = y; } else { const r: 0 = y; }
  if (z === "ab") { const r: 0 = z; } else { const r: 0 = z; }
}
export function cases(k: "a" | "b" | "c") {
  switch (k) { case "a": return 1; case "a": { const r: 0 = k; return 2; } case "b": return 3; }
  const r: 0 = k; return k === "a" ? 1 : 2;
}
