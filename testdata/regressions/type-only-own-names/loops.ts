// In a loop an argument can come back to the declaration through the variable that the loop assigns.
interface Tree { parent: Tree | undefined; name: string }
declare function up(node: Tree): { parent: Tree | undefined };
export function root(start: Tree) {
  let node: Tree | undefined = start;
  while (node) {
    const parent = up(node).parent;
    node = parent;
  }
}
declare function wrap(node: string): Promise<string | undefined>;
export async function last(start: string) {
  let node: string | undefined = start;
  do {
    const next = node ? await wrap(node) : undefined;
    node = next;
  } while (node);
}
declare function lookup(id: number): number | undefined;
export function ids(start: number | undefined) {
  for (let id = start; id !== undefined; ) {
    const [next] = [lookup(id)];
    id = next;
  }
}
export function matches(all: string[]) {
  let text: string | null = "";
  for (const one of all) {
    const match = /x/.exec(text ?? one)!;
    text = match.index > 3 ? match[0] : null;
  }
}
