import { type AST, parse } from "svelte/compiler";

/*
 * The rules of the design system, for the files of `src` (see `STYLE_GUIDE.md`, and the component catalog in
 * `src/lib/shared/ui/README.md`):
 * 1. no raw color of the Tailwind palette, nor `white` or `black`;
 * 2. no literal color;
 * 3. no text size or radius that isn't a token;
 * 4. nothing that reads the theme of the operating system, apart from what applies the user's choice.
 * And outside of `shared/ui`, where the appearance only comes from the shared components:
 * 5. only placement classes;
 * 6. no `<style>` block, and only structure elements.
 */

/** A file of `src`, at `path` relative to it (e.g. `lib/shared/ui/atoms/Button.svelte`). */
export type SourceFile = { path: string; source: string };

export type Violation = { path: string; line: number; reason: string };

const UI = "lib/shared/ui/";
/** What defines the tokens, and the colors that the user can pick: their data. */
const UNCHECKED = new Set([`${UI}theme.css`, `${UI}colorPresets.ts`]);
const THEME_READERS = new Set(["lib/shell/themeState.svelte.ts", "app.html"]);

const PALETTE =
  "slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose";

/** Looked for in the code, without its comments: in any file. */
const PATTERNS: readonly (readonly [RegExp, string])[] = [
  [
    new RegExp(`[\\w:-]*\\b(?:${PALETTE})-\\d{2,3}\\b(?:/[\\w.[\\]%]+)?`, "g"),
    "a raw color: use a token",
  ],
  [
    /[\w:]*(?:bg|text|border(?:-[xytrblse])?|ring|outline|fill|stroke|from|via|to|shadow|divide|decoration|placeholder|caret|accent|color)-(?:white|black)\b(?:\/[\w.[\]%]+)?/g,
    "a raw color: use a token",
  ],
  [/\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch)\([^)]*\)?/g, "a literal color"],
  [
    /(?<=[\s"'`:(,[])#(?:[\da-f]{8}|[\da-f]{6}|[\da-f]{3,4})\b(?![\w/-])/gi,
    "a literal color",
  ],
  [
    /\btext-(?:\[(?:length:)?[\d.][^\]]*\]|(?:xs|sm|base|lg|\d?xl)\b(?:\/[\w.[\]]+)?)/g,
    "not a text size of the design system",
  ],
  [
    /\brounded(?:-(?:[xytrblse]|[trbl][trbl]|s[se]|e[se]))?-(?:\[[^\]]*\]|xs\b|[34]xl\b)/g,
    "not a radius of the design system",
  ],
  [/(?<![\w-])dark:[\w-]*/g, "the theme changes the tokens, not the classes"],
];

/** Only in styles: elsewhere, they're words. */
const STYLE_PATTERNS: readonly (readonly [RegExp, string])[] = [
  [/(?<=[\s:(,])(?:white|black)\b(?!-)/g, "a raw color: use a token"],
  [
    /\brounded(?:-(?:[xytrblse]|[trbl][trbl]|s[se]|e[se]))?(?=[\s;])/g,
    "not a radius of the design system",
  ],
  [
    /\b(?:font-size|border-radius):\s*[\d.]+[a-z]+/g,
    "neither a text size nor a radius of the design system",
  ],
];

/** What only places an element: section 1.1 of the catalog. */
const PLACEMENT =
  /^(?:flex|inline-flex|grid|inline-grid|block|inline-block|contents|hidden|flex-(?:row|col|wrap|nowrap)(?:-reverse)?|order-.+|(?:justify|items|self|content|place)-.+|grid-(?:cols|rows|flow)-.+|(?:col|row)-(?:span|start|end)-.+|auto-(?:cols|rows)-.+|gap(?:-[xy])?-.+|m[xytrblse]?-.+|flex-(?:\d.*|none|auto|initial|\[.+\])|grow(?:-.+)?|shrink(?:-.+)?|basis-.+|(?:min-|max-)?[wh]-.+|size-.+|aspect-.+|relative|absolute|fixed|sticky|isolate|(?:inset(?:-[xy])?|top|right|bottom|left|start|end)-.+|z-(?:raised|floating)|overflow-.+)$/;
/** A container, and what depends on its size. */
const CONTAINER = /^@container(?:\/[\w-]+)?$/;
const CONTAINER_VARIANT = /^@(?:min-|max-)?(?:\w+|\[[^\]]+\])(?:\/[\w-]+)?:/;

const isPlacement = (name: string): boolean => {
  if (CONTAINER.test(name)) return true;
  let rest = name;
  while (CONTAINER_VARIANT.test(rest))
    rest = rest.replace(CONTAINER_VARIANT, "");
  return PLACEMENT.test(rest.replace(/^-/, ""));
};

/** For `style:`, from data. */
const PLACEMENT_PROPERTY =
  /^(?:--.+|(?:min-|max-)?(?:width|height|inline-size|block-size)|top|right|bottom|left|inset(?:-.+)?|grid-.+|flex-.+|order|margin(?:-.+)?|gap)$/;

const STRUCTURE = new Set(
  "div span main section article aside header footer nav form ul ol li".split(
    " ",
  ),
);
const INSTEAD: Readonly<Record<string, string>> = {
  button: "Pressable, Button or IconButton",
  a: "Link, or Pressable with an href",
  input: "Input or a field",
  textarea: "TextArea or FieldTextArea",
  select: "Select or FieldSelect",
  label: "Label or a field",
  table: "Table",
  dialog: "Modal",
  p: "Text",
  strong: "Text",
  em: "Text",
  time: "Text",
  code: "Code",
  kbd: "Kbd",
  mark: "Highlight",
  dl: "DescriptionList",
  hr: "Divider",
  img: "Avatar",
  svg: "Icon, with a drawing in a folder icons/",
};

/** `source` with its comments blanked, so that lines and offsets stay the same. */
const withoutComments = ({ path, source }: SourceFile): string => {
  const blank = (text: string) => text.replace(/[^\n]/g, " ");
  const code = source
    .replace(/<!--[\s\S]*?-->/g, blank)
    .replace(/\/\*[\s\S]*?\*\//g, blank);
  return path.endsWith(".css")
    ? code
    : code.replace(/(?<=^|[\s;{(])\/\/.*$/gm, blank);
};

/** The class names in an expression, wherever they are in it: a condition, an array, the keys of an object... */
type Found = { names: string; start: number; built?: boolean };

const classesIn = (node: unknown): Found[] => {
  if (Array.isArray(node)) return node.flatMap(classesIn);
  if (typeof node !== "object" || node === null) return [];
  const { type, start } = node as { type?: string; start: number };
  const record = node as Record<string, unknown>;
  switch (type) {
    case "Literal":
      return typeof record.value === "string"
        ? [{ names: record.value, start }]
        : [];
    case "Text":
      return [{ names: String(record.data), start }];
    case "TemplateLiteral": {
      const quasis = record.quasis as { value: { cooked: string } }[];
      return [
        {
          names: quasis.map(({ value }) => value.cooked).join(" "),
          start,
          // Unless spaces keep the names whole
          built: quasis.some(
            ({ value: { cooked } }, i) =>
              (i > 0 && !/^(\s|$)/.test(cooked)) ||
              (i < quasis.length - 1 && !/(^|\s)$/.test(cooked)),
          ),
        },
        ...classesIn(record.expressions),
      ];
    }
    case "Property": {
      const key = record.key as Record<string, unknown>;
      const name = key.type === "Identifier" ? key.name : key.value;
      return record.computed
        ? classesIn(key)
        : [{ names: String(name), start }];
    }
    // What's compared isn't a class
    case "BinaryExpression":
      return record.operator === "+" ? [{ names: "", start, built: true }] : [];
    case "ConditionalExpression":
      return classesIn([record.consequent, record.alternate]);
    case "LogicalExpression":
      return classesIn(
        record.operator === "&&" ? record.right : [record.left, record.right],
      );
    case "CallExpression":
      return classesIn(record.arguments);
    case "MemberExpression":
    case "Identifier":
      return [];
    default:
      return Object.entries(record).flatMap(([key, value]) =>
        key === "metadata" || key === "loc" ? [] : classesIn(value),
      );
  }
};

/** Every element and component of a template, however nested. */
const elementsIn = (node: unknown): AST.ElementLike[] => {
  if (Array.isArray(node)) return node.flatMap(elementsIn);
  if (typeof node !== "object" || node === null) return [];
  const { attributes, type } = node as { attributes?: unknown; type?: string };
  const inside = Object.entries(node).flatMap(([key, value]) =>
    ["metadata", "loc", "expression", "attributes", "parent"].includes(key)
      ? []
      : elementsIn(value),
  );
  return Array.isArray(attributes) && type !== "SvelteOptions"
    ? [node as AST.ElementLike, ...inside]
    : inside;
};

/** How `file` breaks the rules, in the order of its lines. */
export const violationsOf = (file: SourceFile): Violation[] => {
  const { path, source } = file;
  if (UNCHECKED.has(path)) return [];
  const violations: Violation[] = [];
  const flag = (start: number, reason: string) =>
    violations.push({
      path,
      line: source.slice(0, start).split("\n").length,
      reason,
    });
  const search = (
    text: string,
    patterns: readonly (readonly [RegExp, string])[],
    offset = 0,
  ) => {
    for (const [pattern, reason] of patterns) {
      for (const { 0: found, index } of text.matchAll(pattern))
        flag(offset + index, `${found.trim()}: ${reason}`);
    }
  };

  const code = withoutComments(file);
  search(code, PATTERNS);
  if (path.endsWith(".css")) search(code, STYLE_PATTERNS);
  const style = code.match(/<style\b[^>]*>([\s\S]*?)<\/style>/);
  if (path.endsWith(".svelte") && style)
    search(
      style[1],
      STYLE_PATTERNS,
      (style.index ?? 0) + style[0].indexOf(">"),
    );
  if (!THEME_READERS.has(path)) {
    search(code, [
      [/prefers-color-scheme/g, "only the state of the theme reads it"],
    ]);
  }

  const inIcons = path.split("/").includes("icons");
  if (path.startsWith(UI) || inIcons || !path.endsWith(".svelte"))
    return violations.sort((a, b) => a.line - b.line);

  const { css, fragment } = parse(source, { modern: true });
  if (css) flag(css.start, "a <style> block: only shared/ui has styles");
  for (const element of elementsIn(fragment)) {
    if (element.type === "RegularElement" && !STRUCTURE.has(element.name)) {
      const instead = /^h[1-6]$/.test(element.name)
        ? "Heading"
        : INSTEAD[element.name];
      flag(
        element.start,
        `<${element.name}>: use ${instead ?? "a shared component"}`,
      );
    }
    if (element.type === "SvelteElement")
      flag(element.start, "<svelte:element>: use a shared component");
    for (const attribute of element.attributes) {
      if (attribute.type === "ClassDirective" && !isPlacement(attribute.name))
        flag(attribute.start, `${attribute.name}: not a placement class`);
      if (
        attribute.type === "StyleDirective" &&
        !PLACEMENT_PROPERTY.test(attribute.name)
      )
        flag(attribute.start, `style:${attribute.name}: not a placement`);
      if (attribute.type !== "Attribute") continue;
      if (attribute.name === "style" && element.type === "RegularElement")
        flag(attribute.start, "style: use style: with a placement property");
      if (attribute.name !== "class" || attribute.value === true) continue;
      for (const { names, start, built } of classesIn(attribute.value)) {
        if (built) {
          flag(start, "a class name built from parts: write it whole");
          continue;
        }
        for (const name of names.split(/\s+/).filter(Boolean)) {
          if (!isPlacement(name)) flag(start, `${name}: not a placement class`);
        }
      }
    }
  }
  return violations.sort((a, b) => a.line - b.line);
};

export const describeViolation = ({ path, line, reason }: Violation): string =>
  `src/${path}:${line} ${reason}`;
