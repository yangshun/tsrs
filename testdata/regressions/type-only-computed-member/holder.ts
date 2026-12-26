import { name } from "./name";
name;
export class Holder {
  static readonly key = "x";
  static readonly size = 1;
  static [name] = 1;
}
