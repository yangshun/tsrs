import { start } from "./uses";
export type Same<A, B> =
  (<T>() => T extends A ? 1 : 2) extends (<T>() => T extends B ? 1 : 2) ? true : false;
export namespace Empty { const hidden = start; hidden; }
export const all = { ...Empty };
export type Tagged = typeof Empty & string;
