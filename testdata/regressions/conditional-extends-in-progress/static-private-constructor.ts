class Foo { static #p = 1; static a = 1; static q() { return Foo.#p; } }
interface FooCtor { new (): {}; a: number; q(): number; prototype: {}; }
export type T1 = FooCtor extends typeof Foo ? "yes" : "no";
export const t1: T1 = "yes";
export const t2: T1 = "no";
declare const f: FooCtor;
export const g: typeof Foo = f;
