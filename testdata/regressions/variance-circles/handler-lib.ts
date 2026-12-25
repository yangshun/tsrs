export interface Route<T> { handler: Handler<[], string, T>; }
export interface Handler<Args extends unknown[], Ctx, Result> {
  call: (...args: Args) => Result;
  route?: Route<Ctx>;
}
