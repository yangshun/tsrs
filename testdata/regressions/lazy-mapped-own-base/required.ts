interface I extends Required<Pick<I, "own" | "b">> { own: 1; b: string }
export const p: Required<Pick<I, "own" | "b">> = { own: 1, b: "" };
export const q: 1 = p.own;
