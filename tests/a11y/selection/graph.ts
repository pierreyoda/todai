import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, posix, sep } from "node:path";
import { fileURLToPath } from "node:url";

/** The files are told by their path from there, as Git does. */
const ROOT = fileURLToPath(new URL("../../..", import.meta.url));

export const read = (path: string): string =>
  readFileSync(join(ROOT, path), "utf8");

export const filesIn = (folder: string): string[] =>
  readdirSync(join(ROOT, folder), { recursive: true, encoding: "utf8" })
    .map((path) => `${folder}/${path.split(sep).join("/")}`)
    .sort();

const isFile = (path: string): boolean =>
  statSync(join(ROOT, path), { throwIfNoEntry: false })?.isFile() ?? false;

/** Those of `tsconfig.json`. */
const ALIASES: readonly [RegExp, string][] = [
  [/^#shared\/(.*)$/, "src/lib/shared/$1"],
  [/^#shell\/(.*)$/, "src/lib/shell/$1"],
  [/^#core\/(.*)$/, "src/lib/core/$1/index.ts"],
  [/^#domains\/(.*)$/, "src/lib/domains/$1/index.ts"],
];
const ENDS = ["", ".ts", ".svelte", ".svelte.ts", "/index.ts"];
const IMPORT = /\b(?:from|import)\s*\(?\s*["']([^"'\n]+)["']/g;

/** The file that `name` is in `importer`: none for a package. */
const resolve = (importer: string, name: string): string | undefined => {
  const alias = ALIASES.find(([pattern]) => pattern.test(name));
  if (!alias && !name.startsWith(".")) return undefined;
  const path = alias
    ? name.replace(...alias)
    : posix.join(posix.dirname(importer), name);
  const found = ENDS.map((end) => path + end).find(isFile);
  if (!found) throw new Error(`${importer}: "${name}" is not a file`);
  return found;
};

const imports = new Map<string, string[]>();
const importsOf = (path: string): string[] => {
  const known = imports.get(path);
  if (known) return known;
  const found = /\.(svelte|ts)$/.test(path)
    ? [...read(path).matchAll(IMPORT)].flatMap(
        ([, name]) => resolve(path, name) ?? [],
      )
    : [];
  imports.set(path, found);
  return found;
};

/** `path`, and all that it imports, directly or not. */
export const closureOf = (path: string): Set<string> => {
  const seen = new Set([path]);
  // A set also goes through what's added on the way
  for (const file of seen) for (const next of importsOf(file)) seen.add(next);
  return seen;
};
