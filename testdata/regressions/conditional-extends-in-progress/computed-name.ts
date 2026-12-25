interface Text { text: string }
type Known<T> = T extends Text | Element1 ? 'known' : 'unknown';
const tag = null! as Known<Text>;
interface Element1 { [tag]: true; children: Element1[] }
declare const e: Element1;
export const n: true = e.known;
