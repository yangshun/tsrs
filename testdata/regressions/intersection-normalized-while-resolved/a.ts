// `{ [x: string]: typeof value }` looks empty while its members are resolved, and is not.
declare function choose<T>(from: () => T): 1;
export function f<T, K extends keyof T>() {
    type Both = Partial<T>[K] & { [x: string]: typeof value };
    const value = choose(() => null! as Both satisfies T[K]);
    const a: T[K] = null! as Both;
}
