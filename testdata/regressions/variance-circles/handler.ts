// tsgo measures the variances of all type parameters of a generic together. Ctx counts as independent, because Route
// and Handler refer to each other. Measured alone, Ctx is covariant.
import { Handler } from "./handler-lib";
declare let x: Handler<[], number, 1>;
declare let y: Handler<[], string, 1>;
y = x;
x = y;
