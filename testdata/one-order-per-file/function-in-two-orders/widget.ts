import { lazy } from "./use";
export declare const options: Options;
export class Widget {
  size = lazy(() => {
    const own: Options = { size: "large" };
    return own;
  });
}
type Sized<T> = Partial<({ [K in "size"]: T } & { size: () => void }) | {}>;
export type Options = Partial<({ [K in "size"]: Sized<Widget[K]>[K] } & { size: () => void }) | {}>;
