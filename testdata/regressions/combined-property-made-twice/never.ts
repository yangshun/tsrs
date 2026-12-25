// `Both` is never, although `mode` was `any` for the inner request.
declare function choose<T>(from: () => T): "a";
type Both = typeof Store & { mode: 1 };
const first = null! as { [K in keyof Both]: Both[K] };
class Store {
    static mode = choose(() => ({ mode: 2 } satisfies Both));
}
const last: 5 = null! as Both;
export {};
