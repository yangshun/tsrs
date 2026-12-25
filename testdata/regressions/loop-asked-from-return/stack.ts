// An array without a type annotation: the type of `stack` lacked the kinds that the loop assigns.
interface Leaf { kind: "leaf"; next: Item } interface Pair { kind: "pair"; next: Item } interface Root { kind: "root"; next: Item }
type Item = Leaf | Pair | Root;
declare function visit(item: Item): boolean;
declare function drain(items: Item[]): number;
export function walk(root: Root, more: () => boolean) {
  if (!more()) return 0;
  const stack = [];
  let item: Item = root;
  while (more()) {
    visit(item);
    stack.push(item);
    if (more()) item = stack.pop()!;
    else item = item.next;
  }
  if (stack[0].kind === "leaf") return 1;
  return drain(stack);
}
