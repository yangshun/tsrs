// tsgo throws the error in the inner m away. With --fast the argument is checked after d has its type, and it is reported.
import { text } from "./t";
interface I { a: 1 }
export const d = { b: 1, m() { return [text({ m() { return I; } })]; } };
export const z: string = d;
