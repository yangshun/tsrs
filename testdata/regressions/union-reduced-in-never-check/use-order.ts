// The same when the names that the members of an intersection share are tested in another order (--fast).
import type { SavedDraft, Shape } from "./order";
export function impossible(x: SavedDraft): never { return x; }
export function xOf(shape: Shape): number { return shape.x; }
export const wrong: Shape = { kind: "circle" };
