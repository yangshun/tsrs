// A generic type is replaced by its constraint in the position of an argument only.
interface Row { id: number; name: string; done: boolean }
declare class Table { load<K extends keyof Row>(column: K, at: number): Promise<Row[K]>; }
declare function print(value: string | number | boolean | null): string;
export class Reader {
  constructor(private table: Table, private rows: number) {}
  async last<K extends keyof Row>(column: K) {
    if (this.rows === 0) return "nothing";
    let value: string | number | boolean | null | undefined = await this.table.load(column, 0);
    for (let i = 1; i < this.rows; i++) {
      if (value !== "") value = await this.table.load(column, i);
    }
    return print(value);
  }
}
