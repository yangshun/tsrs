function f<T extends Readonly<U>, U extends Readonly<T>>(x: T, y: U) { const p: T = {}; const q: U = {}; }
export {};
