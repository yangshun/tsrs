// `first` in enum.ts depends on nothing but itself. Still it matters who asks first: the argument that `asked` leads to asks for
// the values of the enum, which need `first`.
import { asked, first } from "./enum";
export const useAsked = asked.v;
export const useFirst = first;
export const start = 1;
