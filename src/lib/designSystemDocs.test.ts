import { readdirSync, readFileSync } from "node:fs";
import { join, sep } from "node:path";
import { describe, expect, it } from "vitest";
import { readTokens, toRgba } from "../../tests/design-system/contrast";
import { SRC } from "../../tests/design-system/files";

/*
 * The documents of the design system, checked against the code: the catalog against the component files, and the
 * style guide against `theme.css`. Each test fails when a document and the code disagree.
 */

const UI = join(SRC, "lib/shared/ui");
const CATALOG = readFileSync(join(UI, "README.md"), "utf8");
const GUIDE = readFileSync(join(SRC, "../STYLE_GUIDE.md"), "utf8");
const THEME = readFileSync(join(UI, "theme.css"), "utf8");

/** The part of the catalog that lists the components: sections 3 to 7, before the migration of section 8. */
const LISTED = CATALOG.slice(
  CATALOG.indexOf("## 3. Behaviors"),
  CATALOG.indexOf("## 8. Migration"),
);

/** The components of `shared/ui`: a `.svelte` file, or a behavior, by its name. */
const componentNames = (): Set<string> => {
  const names = new Set<string>();
  for (const path of readdirSync(UI, { recursive: true, encoding: "utf8" })) {
    const parts = path.split(sep);
    if (parts.includes("icons") || parts.includes("previews")) continue;
    const file = parts.at(-1) ?? "";
    if (file.endsWith(".svelte")) names.add(file.replace(/\.svelte$/, ""));
    if (
      parts[0] === "behaviors" &&
      file.endsWith(".ts") &&
      !file.endsWith(".test.ts")
    )
      names.add(file.replace(/(\.svelte)?\.ts$/, ""));
  }
  return names;
};

describe("the catalog and the components", () => {
  // Each row of a table names a component, or several, in its first cell
  const rowNames = new Set(
    LISTED.split("\n")
      .filter((line) => line.startsWith("| `"))
      .flatMap((line) => line.split("|")[1]?.match(/`[A-Za-z][\w]*`/g) ?? [])
      .map((name) => name.slice(1, -1)),
  );
  const names = componentNames();

  it("name only components that exist", () => {
    const missing = [...rowNames].filter((name) => !names.has(name));
    expect(missing).toEqual([]);
  });

  it("list each component, as a row or as a part of another", () => {
    const unlisted = [...names].filter(
      (name) => !rowNames.has(name) && !CATALOG.includes(`\`${name}\``),
    );
    expect(unlisted).toEqual([]);
  });
});

describe("the style guide and theme.css", () => {
  const tokens = readTokens(THEME);
  const block = (kind: string) => new RegExp(`--${kind}-([a-z0-9-]+):`, "g");
  const declared = (kind: string) =>
    [...THEME.matchAll(block(kind))].map(([, name]) => name);

  /** The name that the guide gives each token: `rounded-lg` for `--radius-lg`, `duration-fast` for a duration. */
  const tokenNames = [
    ...[...tokens.dark.keys()],
    ...declared("shadow").map((name) => `shadow-${name}`),
    ...declared("text")
      .filter((name) => !name.endsWith("line-height"))
      .map((name) => `text-${name}`),
    ...declared("radius").map((name) => `rounded-${name}`),
    ...[...THEME.matchAll(/--transition-duration-([a-z]+):/g)].map(
      ([, name]) => `duration-${name}`,
    ),
    ...declared("ease").map((name) => `ease-${name}`),
  ];

  it("name each token of theme.css", () => {
    const missing = tokenNames.filter((name) => !GUIDE.includes(`\`${name}\``));
    expect(missing).toEqual([]);
  });

  it("give the same color as theme.css, in hexadecimal", () => {
    const toHex = (value: string): string | undefined => {
      const rgba = toRgba(value);
      if (!rgba) return undefined;
      return `#${rgba
        .slice(0, 3)
        .map((channel) =>
          Math.round(Number(channel) * 255)
            .toString(16)
            .padStart(2, "0"),
        )
        .join("")}`;
    };
    const mismatches: string[] = [];
    for (const row of GUIDE.split("\n")) {
      const cells = row.split("|").map((cell) => cell.trim());
      const [, first, dark, light] = cells;
      const name = first?.match(/^`([a-z-]+)`$/)?.[1];
      if (!name || !tokens.dark.has(name) || !dark || !light) continue;
      for (const [theme, cell] of [
        ["dark", dark],
        ["light", light],
      ] as const) {
        const hex = cell.match(/#[\da-f]{6}\b/i)?.[0]?.toLowerCase();
        const value = tokens[theme].get(name) ?? tokens.dark.get(name) ?? "";
        const expected = toHex(value);
        if (hex && expected && hex !== expected)
          mismatches.push(
            `${theme} ${name}: guide ${hex}, theme.css ${expected}`,
          );
      }
    }
    expect(mismatches).toEqual([]);
  });
});
