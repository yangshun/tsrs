export interface I extends Partial<Pick<I, "own">> { own: 1; more?: string }
export declare function f(x: Partial<Pick<I, "own">>): void;
export declare const c: Partial<Pick<I, "own">>;
export interface I2 extends Partial<Pick<I2, "own">> { own: 1; more?: string }
export declare function f2(x: Partial<Pick<I2, "own">>): void;
