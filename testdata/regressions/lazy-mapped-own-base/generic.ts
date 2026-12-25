interface G<T> extends Partial<Pick<G<T>, "own">> { own: T }
export const p: Partial<Pick<G<string>, "own">> = { own: "s" };
export const q: string | undefined = p.own;
export declare const g: G<number>;
export const r: number = g.own;
