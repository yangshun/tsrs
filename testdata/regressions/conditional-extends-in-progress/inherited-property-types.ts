type First<X> = X extends { first: infer I } ? I : 2;
type Pick<X> = X extends Third<infer I> | Fifth ? I : 2;
class Model<X> { x!: X }
declare const own: Own;
class Fourth<T> { m(x: Own) { return x.x; } }
class Own extends (Model<"" extends Fourth<2> ? 1 : 2>) { own = 1; }
const key = null! as [Pick<typeof own>] extends [1] ? "a" : "b";
interface Second { [key]: 1 }
interface Fifth extends Model<Second> { fifth: 1 }
const Base = Model<First<Fourth<{ a: 1 }>>>;
class Third<T> extends Base { third = 1; }
export {};
