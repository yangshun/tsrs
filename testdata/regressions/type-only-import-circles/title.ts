import { state, type State } from "./state";
declare function show(state: State): string;
export const title = () => [show(state)];
