export interface CircleOnly { label: Shape["kind"]; kind: "circle"; radius: number }
export interface SquareOnly { label: string; kind: "square"; side: number }
export type Both = CircleOnly & SquareOnly;
export type Shape = Both | { kind: "point"; x: number };
export interface TitleOptions { only?: Shape["kind"]; title: string }
export type Options = TitleOptions & { only?: string };
