type D = '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7' | '8' | '9';
type Keys = `k${D}${D}${D}`;
type Numbered = { 0: 1; one: 1 };
// `keyof` of this checks the property name `0`, an expression, so tsgo starts the instantiation count over each time.
type Named = { [K in keyof Numbered as 'named']: 1 };
type Light<I> = I extends string ? { [K in 'light']: I } : never;
type Heavy<I> = I extends string ? { [K in Keys as K extends `${string}x` ? never : `h${K}`]: I } : never;
type Lights = Light<'a' | 'b' | 'c' | 'd'>;
type Heavies = Heavy<`${'0' | '1' | '2'}${D}${D}${D}`>;
type Cross = Named & (Lights | Heavies);
declare const key: keyof Cross;
export const s: string = key;
export const bad: number = key;
