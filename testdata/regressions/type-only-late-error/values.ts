import { g } from "./base";
function f() { return { p: missing }; }
export const value = { x: g(f()) };
export const wrong = { y: "" > f };
export function later() { return wrong; }
