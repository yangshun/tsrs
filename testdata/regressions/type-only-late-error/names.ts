// The missing name in values.ts is found in an argument. If a checker leaves that out for uses.ts, it finds the error first
// while it writes the message about `method`, where tsgo throws errors away.
import { use } from "./uses";
export { value, later } from "./values";
export const used = use;
