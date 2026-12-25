type Keys = "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h";
interface A extends Pick<{ [K in Keys]: A[K & keyof A] }, "a" | "b"> { c?: 1 }
export {};
