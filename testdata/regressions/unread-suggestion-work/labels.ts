// The search for `arguments` resolves every identifier of that name, a label too, and reports the ones it cannot find.

/** @param missing not a parameter */
export const arrow = (x: number) => {
  arguments: for (;;) {
    if (x > 1) break arguments;
  }
  return x;
};

/** @param missing not a parameter */
export const plain = (x: number) => {
  outer: for (;;) {
    if (x > 1) break outer;
  }
  return y;
};
