import { key } from "./key";
export interface T { [key]: number; early: string }
export type K = keyof T;
