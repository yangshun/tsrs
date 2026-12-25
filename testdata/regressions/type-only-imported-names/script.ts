declare var self: typeof globalThis;
declare function h(x: unknown): number;
var global = { q: h(self.global) };
