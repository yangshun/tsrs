// While the body of `isStr` is inspected, inference caches that its instantiated signature is no type guard.
declare function run<T>(f: () => T): void;
type Pred<S> = (x: unknown) => x is S & {};
type Any = (x: unknown) => unknown;
declare function g<S>(o: { isStr: Pred<S> | Any; a1: 1; a2: 2; a3: 3; a4: 4; a5: 5; a6: 6; a7: 7; a8: 8; a9: 9; a10: 10; a11: 11; a12: 12; a13: 13; a14: 14; a15: 15; a16: 16; a17: 17; a18: 18; a19: 19; a20: 20 }): S;
declare const c: C;
declare let v: string | number;
function first() { if (c.isStr(v)) { return v; } return ""; }
const r: string = first();
class C {
  a1: 1 = 1; a2: 2 = 2; a3: 3 = 3; a4: 4 = 4; a5: 5 = 5; a6: 6 = 6; a7: 7 = 7; a8: 8 = 8; a9: 9 = 9; a10: 10 = 10;
  a11: 11 = 11; a12: 12 = 12; a13: 13 = 13; a14: 14 = 14; a15: 15 = 15; a16: 16 = 16; a17: 17 = 17; a18: 18 = 18; a19: 19 = 19; a20: 20 = 20;
  isStr(x: unknown) {
    return (run(() => [g(c), g(c), g(c), g(c)]), typeof x === "string");
  }
}
const k = g(c);
const k2: number = k;

export { k2, r };
