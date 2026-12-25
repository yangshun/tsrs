export interface Route<T> { handler: Handler<[], string, T>; }
export interface Handler<Args extends unknown[], Ctx, Event> {
  call: (...args: Args) => void;
  on: (event: Event) => void;
  route?: Route<Ctx>;
}
