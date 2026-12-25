import { readdirSync, readFileSync } from "node:fs";
import { join, sep } from "node:path";
import { describe, expect, it } from "vitest";
import {
  contrast,
  readTokens,
  THEMES,
} from "../../tests/design-system/contrast";
import { checkedFiles, SRC } from "../../tests/design-system/files";
import {
  describeViolation,
  violationsOf,
} from "../../tests/design-system/rules";
import UNMIGRATED from "../../tests/design-system/unmigrated.json";
import UNPREVIEWED from "../../tests/design-system/unpreviewed.json";

/*
 * The design system, checked on the sources: `tests/design-system/rules.ts` holds its rules, and
 * `node tests/design-system/check.ts <part of a path>` tells how a file breaks them.
 */

const SHARED = "lib/shared/ui/atoms/Button.svelte";
const DOMAIN = "lib/domains/tags/ui/TagForm.svelte";

const reasonsOf = (path: string, source: string) =>
  violationsOf({ path, source }).map(({ reason }) => reason);
const styled = (css: string) =>
  `<div class="box"></div>\n\n<style lang="postcss">\n${css}\n</style>\n`;

describe("the rules of the design system", () => {
  it.each([
    [
      "tokens in a shared component",
      SHARED,
      styled(".box { @apply bg-danger/10 text-small rounded-lg; }"),
    ],
    ["placement classes", DOMAIN, `<div class="flex gap-2"></div>`],
    [
      "placement classes that depend on a state",
      DOMAIN,
      `<div class={["grid", open && "mt-2", small ? "w-4" : "w-8", { hidden: !open }]}></div>`,
    ],
    [
      "placement classes that depend on a container",
      DOMAIN,
      `<div class="@container"><div class="@lg:grid-cols-2 @max-md:hidden"></div></div>`,
    ],
    [
      "a placement class on a shared component",
      DOMAIN,
      `<Button class="ml-auto">Save</Button>`,
    ],
    [
      "a position from data",
      DOMAIN,
      `<div style:left={x} style:--tag-color={color}></div>`,
    ],
    [
      "words, comments and anchors that look like colors",
      DOMAIN,
      `<script lang="ts">\n// was text-slate-400, #fff\nconst text = "Black on white, in red";\n</script>\n{#each items as item}<div>{item}</div>{/each}`,
    ],
    [
      "the theme of the system, for the state of the theme",
      "lib/shell/themeState.svelte.ts",
      `const system = matchMedia("(prefers-color-scheme: light)");`,
    ],
    [
      "a drawing in a folder icons/",
      "lib/domains/integrations/ui/icons/IconNotion.svelte",
      `<svg viewBox="0 0 16 16"><path d="M0 0" /></svg>`,
    ],
  ])("allows %s", (_, path, source) => {
    expect(reasonsOf(path, source)).toEqual([]);
  });

  it.each([
    [
      "a raw color",
      SHARED,
      styled(".box { @apply text-slate-400; }"),
      /text-slate-400/,
    ],
    [
      "a variable of the palette",
      SHARED,
      styled(".box { color: var(--color-pink-400); }"),
      /pink-400/,
    ],
    [
      "a raw white, with an opacity",
      SHARED,
      styled(".box { @apply bg-white/5; }"),
      /bg-white\/5/,
    ],
    [
      "a raw color in a script",
      "lib/shared/ui/behaviors/tooltip.ts",
      `hint.className = "text-slate-400";`,
      /text-slate-400/,
    ],
    ["a literal color", SHARED, styled(".box { color: #d4a27f; }"), /#d4a27f/],
    [
      "a function of colors",
      SHARED,
      styled(".box { color: rgb(0 0 0 / 10%); }"),
      /rgb/,
    ],
    [
      "an arbitrary text size",
      SHARED,
      styled(".box { @apply text-[13px]; }"),
      /text-\[13px\]/,
    ],
    [
      "a text size of Tailwind",
      SHARED,
      styled(".box { @apply text-sm/5; }"),
      /text-sm/,
    ],
    [
      "an arbitrary radius",
      SHARED,
      styled(".box { @apply rounded-[3px]; }"),
      /rounded-\[3px\]/,
    ],
    [
      "a dark: variant",
      SHARED,
      styled(".box { @apply dark:text-content; }"),
      /dark:text-content/,
    ],
    [
      "a component that reads the theme of the system",
      SHARED,
      styled("@media (prefers-color-scheme: dark) { .box { margin: 0; } }"),
      /prefers-color-scheme/,
    ],
    [
      "an appearance class",
      DOMAIN,
      `<div class="flex rounded-lg"></div>`,
      /rounded-lg/,
    ],
    [
      "an appearance class in a condition",
      DOMAIN,
      `<div class={["flex", open && "p-4"]}></div>`,
      /p-4/,
    ],
    [
      "an appearance class on a shared component",
      DOMAIN,
      `<Button class="bg-accent">Save</Button>`,
      /bg-accent/,
    ],
    ["a state variant", DOMAIN, `<div class="hover:flex"></div>`, /hover:flex/],
    [
      "a class name built from parts",
      DOMAIN,
      // biome-ignore lint/suspicious/noTemplateCurlyInString: some markup
      "<div class={`gap-${size}`}></div>",
      /built from parts/,
    ],
    [
      "a style from data that isn't a placement",
      DOMAIN,
      "<div style:background-color={color}></div>",
      /background-color/,
    ],
    [
      "a style block",
      DOMAIN,
      `<div></div>\n<style>\ndiv { margin: 0; }\n</style>`,
      /<style> block/,
    ],
    [
      "a raw control",
      DOMAIN,
      "<button onclick={open}>Open</button>",
      /Pressable/,
    ],
    ["a raw text", DOMAIN, "{#if open}<p>Open</p>{/if}", /Text/],
    ["a raw title", DOMAIN, "<Modal><h2>Title</h2></Modal>", /Heading/],
  ])("rejects %s", (_, path, source, reason) => {
    const reasons = reasonsOf(path, source);
    expect(reasons).toHaveLength(1);
    expect(reasons[0]).toMatch(reason);
  });

  it("gives the file, the line and the class", () => {
    const [violation] = violationsOf({
      path: SHARED,
      source: styled(".box {\n  @apply text-slate-400;\n}"),
    });
    expect(describeViolation(violation)).toBe(
      `src/${SHARED}:5 text-slate-400: a raw color: use a token`,
    );
  });
});

describe("the sources", () => {
  const broken = new Map(
    checkedFiles()
      .map((file) => [file.path, violationsOf(file)] as const)
      .filter(([, violations]) => violations.length > 0),
  );

  it("follow the design system, unless they're still to migrate", () => {
    const violations = [...broken]
      .filter(([path]) => !UNMIGRATED.includes(path))
      .flatMap(([, violations]) => violations.map(describeViolation));
    expect(violations).toEqual([]);
  });

  it("leave the list of what's to migrate once they follow it", () => {
    expect(UNMIGRATED.filter((path) => !broken.has(path))).toEqual([]);
  });
});

describe("the colors of the theme", () => {
  const tokens = readTokens(
    readFileSync(join(SRC, "lib/shared/ui/theme.css"), "utf8"),
  );

  it("have a value in the two themes", () => {
    expect(tokens.dark.size).toBeGreaterThan(0);
    expect([...tokens.light.keys()]).toEqual([...tokens.dark.keys()]);
  });

  const TEXT = 4.5;
  const NON_TEXT = 3;
  const SURFACES = ["surface-page", "surface-panel", "surface-raised"];
  /** A hue and a state are also shown on their own tint, at 8%. */
  const TINTED = [
    "accent",
    "danger",
    "warning",
    "success",
    "info",
    ...[...tokens.dark.keys()].filter((name) => name.startsWith("hue-")),
  ];
  type Pair = [foreground: string, background: string[], minimum: number];
  const PAIRS: Pair[] = [
    ...SURFACES.flatMap((surface): Pair[] => [
      ...["content", "content-strong"].flatMap((text): Pair[] =>
        [[], ["fill-subtle"], ["fill"], ["fill-strong"]].map((fill) => [
          text,
          [surface, ...fill],
          TEXT,
        ]),
      ),
      ...[[], ["fill-subtle"], ["fill"]].map(
        (fill): Pair => ["content-muted", [surface, ...fill], TEXT],
      ),
      ...TINTED.flatMap((color): Pair[] => [
        [color, [surface], TEXT],
        [color, [surface, `${color}/8`], TEXT],
      ]),
      // Within a card: on the page only, where its contrast is enough
      ...(surface === "surface-page"
        ? TINTED.map(
            (color): Pair => [
              color,
              [surface, "fill-subtle", `${color}/8`],
              TEXT,
            ],
          )
        : []),
      // The icon of a selected item
      ["accent", [surface, "fill-strong"], NON_TEXT],
      ["content-muted", [surface, "fill-strong"], NON_TEXT],
      ["focus", [surface], NON_TEXT],
      ["focus", [surface, "fill"], NON_TEXT],
    ]),
    ...[
      "accent-solid",
      "accent-solid-hover",
      "danger-solid",
      "danger-solid-hover",
      "selection",
    ].map((solid): Pair => ["content-on-solid", [solid], TEXT]),
  ];

  it.each(THEMES)("are readable in the %s theme", (theme) => {
    const unreadable = PAIRS.map(([foreground, background, minimum]) => ({
      foreground,
      background,
      minimum,
      ratio: contrast(tokens[theme], foreground, background),
    }))
      .filter(({ ratio, minimum }) => ratio < minimum)
      .map(
        ({ foreground, background, minimum, ratio }) =>
          `${theme}: ${foreground} on ${background.join(" + ")}: ${ratio.toFixed(2)}, under ${minimum}`,
      );
    expect(unreadable).toEqual([]);
  });

  it("have the contrast that the style guide gives", () => {
    const rounded = (...args: Parameters<typeof contrast>) =>
      Number(contrast(...args).toFixed(2));
    expect(rounded(tokens.dark, "content", ["surface-page"])).toBe(12.02);
    expect(rounded(tokens.light, "content", ["surface-page"])).toBe(9.88);
    expect(rounded(tokens.dark, "content-on-solid", ["accent-solid"])).toBe(
      4.54,
    );
  });
});

describe("the preview page", () => {
  /** Shown by the components that contain them. */
  const PARTS = ["organisms/charts/DonutSlice", "organisms/charts/DonutSpot"];

  const read = (folder: string) =>
    readdirSync(join(SRC, folder), { recursive: true, encoding: "utf8" })
      .map((path) => path.split(sep).join("/"))
      .filter((path) => path.endsWith(".svelte"));

  it("shows every shared component", () => {
    const previews = read("routes/design-system")
      .map((path) =>
        readFileSync(join(SRC, "routes/design-system", path), "utf8"),
      )
      .join("\n");
    const missing = read("lib/shared/ui")
      .map((path) => path.replace(/\.svelte$/, ""))
      .filter(
        (path) =>
          !path.startsWith("icons/") &&
          !PARTS.includes(path) &&
          !previews.includes(`"#shared/ui/${path}.svelte"`),
      );
    expect(missing.sort()).toEqual([...UNPREVIEWED].sort());
  });
});
