// The search for an identical constituent compares the types of `first`, which leads back to the default of `T`.
declare function read<X>(x: X): X extends { p: 1 } ? 1 : 2;
declare const generic: Generic;
class Generic<T = { first: 1; other: 1 } extends Fields | { z: infer I } ? 1 : 2> { t!: T }
class Fields { first = read(generic); second = 1; }
export {};
