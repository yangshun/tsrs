// An interface can extend a mapped type over itself. The type that is mapped over asks for the members of the
// interface, and that for those of the mapped type, which has none yet. With --fast it then had none for good.
interface I extends Partial<Pick<I, "own">> { own: 1 }
export const p: Partial<Pick<I, "own">> = { own: 1 };
export const q: 1 | undefined = p.own;
export const n: "own" | undefined = null! as keyof typeof p;
