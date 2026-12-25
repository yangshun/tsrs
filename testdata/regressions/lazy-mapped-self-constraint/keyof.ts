function f<T extends { [K in keyof T]: string }>() {
    const u: { x: 0 } | { a: T } = { a: [] };
}
export {};
