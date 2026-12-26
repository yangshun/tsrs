import { value, later } from "./names";
import { Base } from "./base";
export const use = [value];
export class Derived extends Base { method() { return later; } }
