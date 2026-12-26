import { Name } from "./names";
export type At<X, K> = K extends keyof X ? X[K] : "none";
export type Copy<T> = { [K in keyof T]: T[K] };
export interface Table {
  [k: string]: Table["y"];
  y: Name;
  z: "s";
}
