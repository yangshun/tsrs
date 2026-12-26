import "./dictionary-report";
export type Inner = Dictionary & { a: 1 };
export type Dictionary = { [k: string]: Inner };
