interface I extends Partial<Pick<I, "own">> { own: 1; other?: string }
declare function f(p: Partial<Pick<I, "own">>): void;
f({ own: 1 });
declare const i: I;
f(i);
export const z: Partial<Pick<I, "own" | "other">> = i;
