// The first element asks for `keyof G<typeof N>` twice while `mode` and `third` are being resolved, with two answers,
// and tsgo reports an error for each. The second name type of `G<typeof N>` replaces the first one.
type Wrap<K> = K extends string ? `w_${K}` : K;
type G<T extends { mode: unknown; third: unknown }> = {
    [K in "one" as Wrap<K> | keyof (unknown extends T["mode"] ? T["third"] & { two: 1 } : { three: 1 })]: 1;
};
declare function choose<T>(from: () => T): { fast: 1; slow: 2 };
namespace N {
    export const mode = choose(() => [null! as keyof G<typeof N> satisfies "none"]);
    export const third = choose(() => null! as keyof G<typeof N>);
}
export {};
