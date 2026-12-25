// The type of `id` at the loop in the `finally` block is `number | null` when the block is asked first, and `number` when the
// code after it is, where only the normal end of the `try` block counts. tsgo keeps the first answer for good. Without a
// return type annotation the first question comes from `save(id)`. With --fast its arguments used to be left out while the
// return type was inferred: the loop came first, and `save(id)` had a false TS2345.
interface Log { info(text: string, id: number | null): void }
declare const log: Log;
declare const left: string[];
declare function save(id: number): Promise<void>;
export async function saveOne(id: number | null) {
  try { if (id === null) return; } finally { for (const text of left) log.info(text, id); }
  return save(id);
}
export function count(id: number | null) {
  try { if (id === null) return 0; } finally { let i = 3; while (i-- > 0) log.info("left", id); }
  return Number.parseInt("7", id);
}
// tsgo has the error itself when nothing asks for the return type first.
export async function annotated(id: number | null): Promise<void> {
  try { if (id === null) return; } finally { for (const text of left) log.info(text, id); }
  return save(id);
}
