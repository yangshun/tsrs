import { Empty } from "./empty";
declare function g(x: unknown): number;
export const total = { v: g({ ...Empty }) };
