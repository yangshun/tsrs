export interface CircleOnly { label: Shape["kind"]; kind: "circle"; radius: number }
export interface SquareOnly { label: string; kind: "square"; side: number }
export type Both = CircleOnly & SquareOnly;
export type Shape = Both | { kind: "point"; x: number };
export declare class Drawing { constructor(kind: Shape["kind"]); name: string }
