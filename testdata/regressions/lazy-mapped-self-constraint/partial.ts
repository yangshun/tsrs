function f<T extends Partial<T>>() {
    const u: { x: 0 } | { a: T } = { a: [] };
}
export {};
