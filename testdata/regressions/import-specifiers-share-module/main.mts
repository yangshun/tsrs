// Every specifier of a declaration names a member of the same module: each is looked up and reported on its own.
import lib, { a, missingA, b, missingB, type C, D } from "./lib.mjs";
import { default as renamed, a as a2, missingC } from "./lib.mjs";
import * as ns from "./lib.mjs";
import whole, * as both from "./lib.mjs";
// `default` is allowed from a JSON module, the names after it are not.
import { default as data, first, second } from "./data.json" with { type: "json" };
import { default as bare, first as firstBare, second as secondBare } from "./data.json";
import { own, OnlyType, a as starA, missingD } from "./star.mjs";
import Thing, { made, Kind, missingE } from "./equals.cjs";
import { one, Two, missingF } from "ambient";
import { anything, goes } from "shorthand";
import { text, size, missingG } from "./notes.txt";
import { notFound, alsoNotFound } from "./no-such-file.mjs";
import { u1, u2 } from "untyped";
// The same module from a second declaration.
import { a as a3, missingH } from "./lib.mjs";

const numbers: string[] = [a, a2, a3, starA, ns.a, both.a, made, one, size, first, firstBare];
const strings: number[] = [b, text, anything, goes, u1, u2, notFound, alsoNotFound];
const c: C = { c: "" };
const d: D = { d: 1 };
const two: Two = 3;
const kind: Kind = "other";
new OnlyType();
lib(1);
renamed(2);
whole(3);
new Thing().value = "";
export { numbers, strings, c, d, two, kind, own, data, bare, second, secondBare };
