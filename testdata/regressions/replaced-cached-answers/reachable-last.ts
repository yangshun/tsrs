// The same where only the last answer is remembered.
declare function choose<T>(from: () => T): { fail: () => never };
declare const c: boolean;
function f(x: string | number) {
  var fail1: typeof q1.fail;
  var fail2: typeof q2.fail;
  z;
  if (c) {
    fail1();
  } else {
    fail2();
  }
  x = 1;
  var q1 = choose(() => x);
  if (c) { c; } else { c; }
  if (c) { c; } else { c; }
  var q2 = choose(() => [x, x, x, x < 1]);
  var z = x;
}
export {};
