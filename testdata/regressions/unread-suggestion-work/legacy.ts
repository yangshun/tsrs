/** @deprecated use `fresh` */
export function old(callback: (n: number) => void): void {
  callback(1);
}
/** @deprecated */
export const oldValue = 1;
export interface Options {
  /** @deprecated */
  legacy?: number;
  [key: string]: number | undefined;
}
export { old as renamed };
