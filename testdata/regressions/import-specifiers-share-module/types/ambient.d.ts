declare module "ambient" {
  export const one: 1;
  export type Two = 2;
}
declare module "shorthand";
declare module "*.txt" {
  export const text: string;
  export const size: number;
}
