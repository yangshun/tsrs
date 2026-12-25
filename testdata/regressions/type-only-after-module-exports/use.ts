import { alpha, beta, wrap } from "./color";
export default function header() {
  return [wrap(alpha("red", 1))];
}
export const colors = { red: wrap(beta("red")), blue: wrap(alpha("blue", "1")) };
