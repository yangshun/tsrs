import "./open";
export class Table<Row, Meta> {
    defaults?: Partial<Row>;
    compare?: (a: Row, b: Row) => number;
    meta?: Meta;
    open() { return describe(this); }
}
export declare function describe(t: Table<{ id: number }, unknown>): "by id";
export declare function describe(t: object): "other";
