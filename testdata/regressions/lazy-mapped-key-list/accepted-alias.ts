// A mapped type over a list of names whose template reads the mapped type or an interface that extends it. tsgo computes
// the template type and lists the type that is mapped over before it makes a member. --fast made one member at a time and
// met the circle inside a member's type: false TS2615 here and in the next file, lost errors in the others.
type Keys = "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h" | "i" | "j";
type T1 = { [K in Keys]-?: (T1 extends A ? T1["f"] : 2) | string };
interface A { c: string }
export {};
