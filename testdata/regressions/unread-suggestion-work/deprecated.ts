// Uses of deprecated names make suggestions, which the compiler does not print; the errors next to them stay.
import { old, oldValue, renamed, type Options } from "./legacy";

old(old);
old((n) => n.missing);
renamed(oldValue);
const options: Options = { legacy: "1", other: 2 };
options.legacy.toFixed();
options["legacy"] = oldValue.missing;
class Private {
  #unused = 1;
  private alsoUnused = 2;
}
new Private().alsoUnused;
