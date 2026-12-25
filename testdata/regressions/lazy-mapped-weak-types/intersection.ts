// A name that is private in one constituent and in another one too makes the intersection `never`; otherwise it is left out.
class C { private x?: string; }
interface I { x?: string }
interface J { y?: string }
declare const s: { foo: number };
type A = { foo: number } extends Partial<C & { x: 1 }> ? "yes" : "no";
export const a: A = "yes";
type B = { foo: number } extends Partial<I & J> ? "yes" : "no";
export const b: B = "no";
type D = { foo: number } extends Partial<C & J> ? "yes" : "no";
export const d: D = "no";
export const e: Readonly<I & J> = s;
export const f: Partial<C & J> = s;
export const g: Partial<Pick<C & J, "y">> = s;
