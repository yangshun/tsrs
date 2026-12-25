import { count, saveOne } from "./save";
export const total: string = count(1);
export const saved = saveOne(2).then(() => count(null));
