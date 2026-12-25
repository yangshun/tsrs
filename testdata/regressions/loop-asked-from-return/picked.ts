// A false TS7034 and TS7005 for `seen`.
interface Leaf { kind: "leaf"; next: Item } interface Pair { kind: "pair"; next: Item } interface Root { kind: "root"; next: Item }
type Item = Leaf | Pair | Root;
declare function more(): boolean;
declare function pickOne<T>(items: T[]): T;
declare function close(item: Item): number;
export function walk(root: Root, pair: Pair) {
  if (!more()) return 0;
  let item: Item = root;
  let last: Item = pair;
  const seen = [];
  while (more()) {
    while (more()) item = pickOne(seen);
    last = item;
    seen.push(last);
  }
  return close(last);
}
