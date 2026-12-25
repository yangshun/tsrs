type Id<T> = { [K in keyof T]: T[K] };
type Sub<T, K extends keyof T> = { [P in K]?: T[P] };
interface I extends Id<Sub<I, "own">> { own: 1 }
export const p: Id<Sub<I, "own">> = { own: 1 };
export const q: 1 | undefined = p.own;
