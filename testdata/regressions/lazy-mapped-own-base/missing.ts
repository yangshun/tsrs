// "x" is not a property of the interfaces.
interface I1 extends Required<Partial<Pick<I1, "x">>> { own: 1 }
type R = Required<Partial<Pick<I1, "x">>>;
const r: never = null! as R;
const k: never = null! as keyof R;
const v: never = (null! as R).x;
const i: never = (null! as I1).x;
const s: never = { ...(null! as R), z: 1 };
const e: R = {};
interface I2 extends Readonly<Partial<Pick<I2, "x">>> { own: 1 }
const e2: Readonly<Partial<Pick<I2, "x">>> = { y: 1 };
const v2: never = (null! as Readonly<Partial<Pick<I2, "x">>>).x;
export {};
