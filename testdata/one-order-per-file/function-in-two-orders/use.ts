import { Widget } from "./widget";
export const size: 1 = new Widget().size;
export declare function lazy<T>(make: () => T): () => T;
