/** One input of a function: the name has the unit; `kind` is d (number), i (whole number), q (count), t (text), a (range). */
export interface Param {
  name: string;
  kind: "d" | "i" | "q" | "t" | "a" | "g";
  measured: boolean;
}

/** One function of the library, as the generator reads it from the C header. */
export interface Spec {
  name: string;
  excel: string;
  js: string;
  params: Param[];
  out: string;
  mode?: "budget" | "batch";
  plain: boolean;
  u: boolean;
  propagate: boolean;
  reason: string;
  module: string;
  description: string;
}

/** A cell value. */
export type Cell = number | string | boolean | null;
/** The result of an Excel function: a scalar or rows of cells. */
export type Result = Cell | Cell[][];
