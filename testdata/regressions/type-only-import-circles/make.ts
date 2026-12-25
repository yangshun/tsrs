import { run } from "./steps";
declare function show(value: unknown): string;
export function make(n: number) { return show(run(n)); }
