interface I extends Readonly<Partial<Pick<I, "own" | "k2">>> { own: 1; k2: 2 }
export const p: Readonly<Partial<Pick<I, "own" | "k2">>> = { own: 1 };
export const q: 1 | undefined = p.own;
declare const i: I;
export const r: Readonly<Partial<Pick<I, "own" | "k2">>> = i;
