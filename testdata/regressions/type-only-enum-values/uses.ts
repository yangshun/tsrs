import { total, Values } from "./values";
export const usedTotal = total.v;
export const usedValue = Values.A;
// All values of `Values` are computed at once, for `A` too. If somebody asks for `X` first, that is while `X` is computed.
export enum Copies { X = Values.A }
