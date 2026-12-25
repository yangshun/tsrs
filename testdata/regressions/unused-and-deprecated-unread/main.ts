// Without `noUnusedLocals` and with nobody to read suggestions the checker keeps no record of most references. The
// unused renaming of a parameter's property is an error that still needs the record (TS2842).
/** @deprecated */
export function old(): number { return 1; }
/** @deprecated */
export const oldValue = 1;
/** @deprecated */
export interface OldType { a: string }
export interface Uses { /** @deprecated */ p: string; q: OldType }

const text: string = old() + oldValue;
export function uses(u: Uses) { const a: number = u.p; const b: number = u.q; const c: number = u["p"]; }
type Unused = ({ a: string }: { a: number }) => void;
type UsedInType = ({ a: name }: { a: number }) => typeof name;
type UsedLater = ({ a: first }: { a: number }, second: typeof first) => void;
declare function declared({ a: renamed }: { a: number }): typeof renamed;
declare function unused({ a: number }): void;
/** @param missing not a parameter of this function */
export function documented(present: string): number { return present; }
export class Private { private unusedMember = 1; #hidden = 2; }
export const wrong: string = declared({ a: 1 });
