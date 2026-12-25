import { run, type State } from "./run";
declare function report(s: State): string;
export const texts = [report(run(3))];
