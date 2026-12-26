import { Machine } from "./loop";
declare function g(x: unknown): number;
export const z = { v: g(new Machine(1).state) };
