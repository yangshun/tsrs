interface I extends Readonly<Pick<I, "own">> { own: 1 }
export const p: Readonly<Pick<I, "own">> = { own: 1 };
export const q: 1 = p.own;
