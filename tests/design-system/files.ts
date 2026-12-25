import { readdirSync, readFileSync } from "node:fs";
import { join, sep } from "node:path";
import { fileURLToPath } from "node:url";
import type { SourceFile } from "./rules.ts";

export const SRC = fileURLToPath(new URL("../../src", import.meta.url));

/** The files that the rules are about: neither the tests, nor their fixtures. */
export const checkedFiles = (): SourceFile[] =>
  readdirSync(SRC, { recursive: true, encoding: "utf8" })
    .map((path) => path.split(sep).join("/"))
    .filter(
      (path) =>
        /\.(svelte|css|ts|html)$/.test(path) &&
        !/\.test\.ts$|\bfixtures?\b/i.test(path),
    )
    .sort()
    .map((path) => ({ path, source: readFileSync(join(SRC, path), "utf8") }));
