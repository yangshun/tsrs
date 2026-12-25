type Keys = "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h" | "i" | "j";
interface A extends Omit<{ [K in Keys]-?: B["d"] }, "b" | "c"> {}
interface B { d: B["a"]; a?: keyof A }
interface A { 0: A }
export {};
