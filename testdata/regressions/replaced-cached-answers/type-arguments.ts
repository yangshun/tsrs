// The type arguments of `Row<typeof N>` are instantiated twice.
declare function choose<T>(from: () => T): { fast: 1; slow: 2 };
type At1<T> = T[(5 | 6) & keyof T] | "one";
type At2<T> = T[(5 | 6) & keyof T] | "two";
type At3<T> = T[(5 | 6) & keyof T] | "three";
type At4<T> = T[(5 | 6) & keyof T] | "four";
type Row<T> = [1, ...T["mode" & keyof T][]];
declare const row: Row<typeof N>;
const first: readonly unknown[] = row;
const last: 5 = null! as At4<Row<typeof N>>;
namespace N {
    export const mode = choose(() => [row satisfies readonly unknown[], null! as At1<Row<typeof N>>, null! as At2<Row<typeof N>>, null! as At3<Row<typeof N>>]);
}
export {};
