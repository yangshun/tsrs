import { label } from "./label";
interface Leaf { kind: "leaf"; next: Item } interface Pair { kind: "pair"; next: Item } interface Root { kind: "root"; next: Item }
export type Item = Leaf | Pair | Root;
declare function visit(item: Item): boolean;
export function walk(root: Root, more: () => boolean) {
  const title = label(root, more);
  const stack = [];
  let item: Item = root;
  while (more()) {
    visit(item);
    stack.push(item);
    if (more()) item = stack.pop()!;
    else item = item.next;
  }
  if (stack[0].kind === "leaf") return title.length;
  return stack;
}
