// The same through a parameter type of the function that the argument calls.
declare function choose<T>(from: () => T): "a";
declare function take(options: { kind?: typeof N.mode }): void;
export namespace N {
  export const mode = choose(() => take({ kind: "a" }));
}
const n2: "b" = N.mode;
