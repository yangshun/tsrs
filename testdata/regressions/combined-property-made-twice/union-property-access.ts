// The same with an indexed access of two properties instead of a narrowing.
declare function choose<T>(from: () => T): { fast: 1; slow: 2 };
type At1<T, K extends keyof T> = T[K] | "one";
type At2<T, K extends keyof T> = T[K] | "two";
type At3<T, K extends keyof T> = T[K] | "three";
type AB = typeof A | typeof B;
let first: AB["mode"];
declare const third: At3<AB, "x" | "mode">;
const list: 5 = third;
namespace A {
    export const x = 1;
    export const mode = choose(() => [null! as At1<AB, "x" | "mode">, null! as At2<AB, "x" | "mode">]);
}
namespace B {
    export const x = 2;
    export const mode = { other: 1 };
}
export {};
