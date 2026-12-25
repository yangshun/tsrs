// No constituent matches, then `typeRelatedToDiscriminatedType` asks for the type of `c`.
type Key<T> = T extends { a: infer A } | Fields ? "k" : "c";
class Fields { a!: 1; c?: Key<{ c: 3 }> }
export {};
