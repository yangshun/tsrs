// Ctx is independent (see handler.ts), so both arguments give ordinary candidates for T.
import { Handler } from "./infer-lib";
declare function pick<T>(x: Handler<[], T, 1>, y: Handler<[], T, 1>): T;
declare let x: Handler<[], { a: 1 }, 1>;
declare let y: Handler<[], { a: 1; b: 1 }, 1>;
const r = pick(x, y);
const s: { c: 1 } = r;
