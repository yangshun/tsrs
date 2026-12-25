// `fail1` returns never, but not yet when the initializer of `q1` asks whether the end of the `if` is reachable.
declare function choose<T>(from: () => T): { fail: () => never };
declare const c: boolean;
declare const n: number;
function f(x: string | number) {
  z;
  if (c) {
    x = "s";
  } else {
    if (c) {
      fail1();
    } else {
      fail2();
    }
    n === 1 || n === 2 ? c : c;
    x = 1;
  }
  var q1 = choose(() => x);
  var fail1: typeof q1.fail;
  if (c) { c; } else { c; }
  if (c) { c; } else { c; }
  var q2 = choose(() => { if (c) { x < 1; return [x, x, x]; } return 0; });
  var fail2: typeof q2.fail;
  var z = x;
}
export {};
