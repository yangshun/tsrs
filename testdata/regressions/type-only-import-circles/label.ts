import { walk } from "./tree";
export function label(root: Parameters<typeof walk>[0], more: () => boolean) { return String(walk(root, more)); }
