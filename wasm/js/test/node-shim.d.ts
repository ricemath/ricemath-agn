// The parts of Node that the tests use (the gate has no @types/node and no network).
declare module "node:assert/strict" {
  const assert: {
    equal(actual: unknown, expected: unknown, message?: string): void;
    notEqual(actual: unknown, expected: unknown, message?: string): void;
    deepEqual(actual: unknown, expected: unknown, message?: string): void;
    ok(value: unknown, message?: string): void;
    throws(fn: () => unknown, check?: (error: unknown) => boolean): void;
  };
  export default assert;
}
declare module "node:fs" {
  const fs: {
    readFileSync(path: string): Uint8Array;
    readFileSync(path: string, encoding: "utf8"): string;
    readdirSync(path: string): string[];
  };
  export default fs;
}
declare module "node:path" {
  const path: {
    resolve(...parts: string[]): string;
    dirname(p: string): string;
    join(...parts: string[]): string;
  };
  export default path;
}
declare module "node:url" {
  export function fileURLToPath(url: string | URL): string;
}
declare const process: { argv: string[]; exit(code?: number): never };
