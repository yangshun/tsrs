import { start } from "./uses";
box.text();
export declare const box: Box<any, any, any>;
export class Box<A extends B | C, B extends A, C extends B> {
  constructor(public c: C) {}
  text() { return this.c.toString(); }
}
export const keep = start;
