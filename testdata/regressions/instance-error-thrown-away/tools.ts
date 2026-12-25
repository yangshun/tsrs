// user.ts causes a circular constraint of `K` in `Id`. tsgo has collected the errors of this file by then and throws that
// one away. With --fast and several checkers a checker can check user.ts first, and the error was printed.
export type Id<T> = { [K in keyof T]: T[K] };
export type Box<T> = { [K in keyof T]: {} };
