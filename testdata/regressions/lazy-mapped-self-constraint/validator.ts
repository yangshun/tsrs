// The type that `Validator<T>` maps over is `T`, whose apparent type is `Validator<T>` again. With --fast tsrs asked it for its
// names without an end and overflowed the stack.
type Validator<T> = { [K in keyof T]: (value: T[K]) => boolean };
function f<T extends Validator<T>>(rules: T): T { const r: T = {}; return r; }
export {};
