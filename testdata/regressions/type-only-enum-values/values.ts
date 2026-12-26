import { Copies } from "./uses";
declare function g(x: unknown): number;
export const total = { v: g(Copies.X) };
export enum Values { A = 1, B = Copies.X, C }
