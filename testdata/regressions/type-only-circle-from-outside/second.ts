import { wrapped, start } from "./first";
declare function wrap<T>(f: () => T): { v: T };
start;
export const list = [wrapped.v, wrapped.v];
export const loop = wrap(() => loop);
