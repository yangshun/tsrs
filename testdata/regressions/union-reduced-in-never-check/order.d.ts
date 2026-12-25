export interface CircleOnly { label: Shape["kind"]; kind: "circle"; radius: number }
export interface SquareOnly { label: string; kind: "square"; side: number }
export type Both = CircleOnly & SquareOnly;
export type Shape = Both | { kind: "point"; x: number };
export interface Saved { state: "saved"; of: string }
export interface Draft { of: Both["kind"]; state: "draft" }
export type SavedDraft = Readonly<Saved> & Draft;
