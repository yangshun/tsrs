// The error in f is found while the message about D.m is made, three levels deep, where tsgo throws errors away. tsgo
// reports it since it has evaluated f for d before.
import { Base } from "./t";
import { d } from "./values";
import { later } from "./later";
export const use = [d];
export class D extends Base { m() { return later; } }
