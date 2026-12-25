// The type of a parameter without an annotation is part of the signature that its default value asks for.
import { g, gc, gf, text } from "./g";
export function annotated(a = { q: gf(annotated) }): void {}
export function called(a = { q: g(called(undefined!)) }): void {}
export class Constructor { constructor(a = { q: gc(Constructor) }) {} }
export class ParameterProperty { constructor(public a = { q: g(ParameterProperty.prototype.a) }) {} }
export class Method { m(a = { q: gf(new Method().m) }): void {} }
// What refers to the function in another way asks for the type of the parameter too. This is not circular.
export const defaulted = (a = [text(alias), alias]) => 0;
export const alias = defaulted;
