import { At, Copy, Table } from "./types";
export type Name = At<Copy<Table>, "z">;
