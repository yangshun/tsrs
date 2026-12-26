import { f } from "./lib";
declare function g(x: unknown): number;
export const value = { p: g(f()) };
