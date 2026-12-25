export interface Options { name: string; size?: number }
export interface Handle { id: number; open(options: Options): Handle }
export interface Named { name: string }

export declare function make(options: Options, more?: string): Handle;
export declare function pick<T>(value: T, options?: Options): T;
export declare function read<T>(path: string, options: Options): Promise<T>;
export declare function named<T extends Named, U = T[]>(value: string): U;
export declare function each(use: (event: { type: string }, index: number) => void): Handle;
export declare function wrap(get: () => unknown): number;

export declare function either(how: string): Handle;
export declare function either(how: number, options: Options): Handle;
export declare function differs(how: string): string;
export declare function differs(how: number): number;
export declare function parse<T>(text: string): T;
export declare function parse<T>(text: string, or: T): T;
export declare function load<T>(text: string): T;
export declare function load<T>(text: string, all: boolean): T[];

export declare function ensure(value: unknown, how: "string"): asserts value is string;
export declare function ensure(value: unknown, how: "number"): asserts value is number;
export declare function fail(options: Options): never;

export declare class Box<T> {
  constructor(value: T);
  constructor(value: T, options: Options);
  value: T;
}
export declare class Plain { constructor(options: Options); id: number }
export declare class Hidden { private constructor(options: Options); id: number }
export declare function base<T>(name: string): new () => T;

export declare function map<T, U>(from: T[], by: (value: T, key: U) => unknown): unknown[];
export declare function map<T, U, V>(from: T[], by: (value: T, key: U) => V): V[];
