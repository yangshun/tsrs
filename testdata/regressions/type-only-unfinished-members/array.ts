import "./array-report"; // which is checked after array-uses.ts and before this file
type Limit<X> = readonly unknown[];
export type Boxes<T extends Limit<Boxes<any>>> = { [K in keyof T]: "" };
