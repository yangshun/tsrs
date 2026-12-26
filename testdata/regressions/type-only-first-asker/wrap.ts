import { list } from "./list";
declare function text(x: unknown): string;
export function wrap() { return { r: text(list) }; }
