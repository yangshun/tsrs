// A renamed binding element of a signature without a body is an error when nothing refers to it, whatever the unused
// options say, so references to binding elements are always recorded.
export type Used = ({ a: used }: { a: number }) => typeof used;
export type Unused = ({ a: unused }: { a: number }) => void;
export type Nested = ({ a: { b: inner }, c: [first] }: { a: { b: number }; c: string[] }) => typeof inner;
export declare function rest({ a: x, ...others }: { a: number; b: string }): typeof x;
export type Shadowed = ({ a: outer }: { a: number }) => ({ a: outer }: { a: string }) => typeof outer;
