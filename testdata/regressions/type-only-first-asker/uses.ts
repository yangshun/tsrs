import { list } from "./list";
import { wrap } from "./wrap";
export const start = 1;
// `list` depends on itself. Go resolves it again for the argument in it. The first one who asks for it gets `string[]`, and all
// others `any`. The argument in wrap.ts comes first.
export const wrapped = [wrap()];
export const second: "any" = list;
