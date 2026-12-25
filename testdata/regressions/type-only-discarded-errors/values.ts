import type {} from "./derived";
import { g } from "./t";
function f() { return { p: missing }; }
export const d = { x: g(f()) };
export const e = { y: "" > f };
