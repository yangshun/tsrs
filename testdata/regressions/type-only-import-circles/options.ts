import { Scanner, type State } from "./scanner";
declare function log(state: State): number;
export class Options { width = [log(new Scanner().scan())]; }
