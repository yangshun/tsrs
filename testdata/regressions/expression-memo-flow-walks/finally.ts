// Whether the end of these functions is reachable depends on the flow walk of the `switch` operand.
type State = "open" | "closed";
declare function read(): State;
declare function log(s: string): void;
declare function fail(): never;
declare function wrap<R>(b: () => R): void;
declare const s: boolean, c: boolean;
export function area(kind: "square" | "circle", n: number): number {
  try {
    switch (kind) {
      case "square":
        return n;
      case "circle":
        return 3 * n;
    }
  } finally {
    const state: State = read();
    switch (state) {
      case "open":
        log("still open");
        break;
    }
  }
}
export function volume(kind: "square" | "circle", n: number): number {
  try {
    switch (kind) {
      case "square":
        return n;
      case "circle":
        return 3 * n;
    }
  } finally {
    const state: State = read();
    switch (state) {
      case "open":
        log("still open");
        break;
    }
  }
}
export function never(x: boolean): number {
  try { fail(); } finally {
    const y = x;
    switch (y) { case true: }
  }
}
export function called(x: boolean) {
  try { fail(); } finally {
    const y = x;
    switch (y) { case true: }
  }
  called(x);
}
const sometimes = () => {
  try { if (c) return 1; fail(); } finally {
    const y = s;
    switch (y) { case true: }
  }
};
sometimes;
wrap(sometimes);
