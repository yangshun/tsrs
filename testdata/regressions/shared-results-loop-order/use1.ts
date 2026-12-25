import { Scanner, scan, scanArrow } from "./lib";
export const text: string = scan("a") + scanArrow("b") + new Scanner().scan("c");
export const length: number = new Scanner().length;
