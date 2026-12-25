// The base expression of `B` needs `Id<A>`, whose `extends` type contains `B`: its members must not be asked for.
type Id<T> = T extends A | B ? 1 : 2;
interface A { a: 1 }
class Model<I> { id!: I; }
const Base = Model<Id<A>>;
class B extends Base { b = 1; }
export const n: 1 = new B().id;
declare function mixin<C extends abstract new (...a: any[]) => {}>(c: C): C;
type Id2<T> = T extends A | B2 ? 1 : 2;
class B2 extends mixin(Model<Id2<A>>) { b = 1; }
export const n2: 1 = new B2().id;
type Id3<T> = T extends A | B3 ? 1 : 2;
class B3 extends mixin(class { v!: Id3<A> }) { b = 1; }
export const n3: 1 = new B3().v;
