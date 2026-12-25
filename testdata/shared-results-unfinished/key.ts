import type { T } from "./types";
export const key = null! as ("late" extends keyof T ? "other" : "late");
