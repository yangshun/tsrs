export interface B<P, Q> { c1: C<string, P[]>; c2: C<Q[], string>; }
export interface A<P, Q> { b: B<string, P[]>; c: C<string, Q[]>; }
export interface C<P, Q> { a1: A<P[], string>; a2: A<string, Q[]>; }
