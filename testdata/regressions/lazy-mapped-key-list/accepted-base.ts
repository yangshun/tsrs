type Keys = "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h" | "i" | "j";
type T2 = Readonly<{ [K in Keys]?: A[K & keyof Readonly<A>] }>;
interface A extends Partial<Pick<T2, "h">> { [k: string]: unknown }
export {};
