export type State = "idle" | "busy" | "done";
export declare function step(state: State): boolean;
export declare function text(value: unknown): string;
export declare function count(value: unknown): number;
