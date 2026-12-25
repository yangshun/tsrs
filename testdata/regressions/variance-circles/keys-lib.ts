export interface D<X, Y> { b: B<X, string>; all: { [K in keyof Y]-?: 1 }; }
export interface B<U, P> { key: keyof U; p: P; c?: C<U>; }
export interface C<T> { d: D<{}, T>; }
