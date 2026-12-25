interface Settings { theme: string; size: number; wide: boolean }
interface Source { name: string; get<K extends keyof Settings>(key: K): Settings[K] }
declare function format(value: string | number | boolean): string;
declare function warn(text: string): void;
export function readSetting<K extends keyof Settings>(key: K, sources: Source[]) {
  if (sources.length === 0) return "";
  let value: string | number | boolean | undefined = sources[0].get(key);
  for (const source of sources) {
    if (value === "") warn(source.name);
    value = source.get(key);
  }
  return format(value);
}
