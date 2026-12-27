import { closureOf, filesIn, read } from "./graph.ts";

/** What to run. `components` are named as in `/design-system?only=`, and `tests` by their path from `tests/a11y`. */
export type Selection = {
  suites: ("design-system" | "app")[];
  components: "all" | string[];
  tests: "all" | string[];
};

export const EVERYTHING: Selection = {
  suites: ["design-system", "app"],
  components: "all",
  tests: "all",
};

const TESTS = "tests/a11y/";
const DESIGN_SYSTEM = "src/routes/design-system/";
const PREVIEWS = `${DESIGN_SYSTEM}previews/`;
const PREVIEW = ".preview.svelte";
/** Around each preview. */
const CARD = `${DESIGN_SYSTEM}PreviewCard.svelte`;
const PREVIEWS_TEST = "previews.a11y.ts";
/** The tests of the design system itself: they run with any of the others. */
const ALWAYS = ["designSystem.a11y.ts", "fonts.a11y.ts"];

type Scope =
  | "nothing"
  | "app"
  /** The previews that import the file. */
  | "importers"
  | "importers and app"
  /** The test itself. */
  | "test"
  | "design-system"
  | "everything";

/** The first one that matches a file tells its scope: without any, it's `everything`. */
const RULES: readonly [RegExp, Scope][] = [
  // No browser test uses them
  [/\.md$|\.test\.ts$/, "nothing"],
  [/^(openspec|src-tauri|tests\/design-system)\//, "nothing"],
  [
    /^(\.editorconfig|\.gitignore|\.github\/CODEOWNERS|rust-toolchain\.toml)$/,
    "nothing",
  ],
  [/^tests\/a11y\/(app\/|screens\.a11y\.ts$)/, "app"],
  [/^tests\/a11y\/previews\.a11y\.ts$/, "design-system"],
  [/^tests\/a11y\/.*\.a11y\.ts$/, "test"],
  [/^src\/routes\/design-system\/previews\//, "importers"],
  [/^src\/routes\/design-system\//, "design-system"],
  // Around all the pages, that of the design system included
  [/^src\/(routes\/\+layout|lib\/shell\/themeState\.)/, "everything"],
  [/^src\/(lib\/(domains|shell)|routes)\//, "app"],
  [/^src\/lib\/(shared|core)\/.*\.(svelte|ts)$/, "importers and app"],
];

const scopeOf = (path: string): Scope =>
  RULES.find(([pattern]) => pattern.test(path))?.[1] ?? "everything";

/** The components that have a preview, with the path of it. */
const previewsByName = (): Map<string, string> =>
  new Map(
    filesIn(PREVIEWS.slice(0, -1))
      .filter((path) => path.endsWith(PREVIEW))
      .map((path) => [path.slice(PREVIEWS.length, -PREVIEW.length), path]),
  );

/** The tests that open one of `components`: each of them has the name of what it opens. */
const testsOf = (components: ReadonlySet<string>): string[] =>
  filesIn(TESTS.slice(0, -1))
    .filter((path) => path.endsWith(".a11y.ts") && scopeOf(path) === "test")
    .filter((path) =>
      [...read(path).matchAll(/"([a-z]+\/[\w/]+)"/g)].some(([, name]) =>
        components.has(name),
      ),
    )
    .map((path) => path.slice(TESTS.length));

/** What to run for the files that changed, by their path from the root of the repository. */
export const selectionOf = (changed: readonly string[]): Selection => {
  const scopes = changed.map((path) => [path, scopeOf(path)] as const);
  const pathsOf = (...wanted: Scope[]) =>
    scopes.flatMap(([path, scope]) => (wanted.includes(scope) ? [path] : []));

  const imported = pathsOf("importers", "importers and app");
  // Not one that was removed
  const edited = pathsOf("test")
    .map((path) => path.slice(TESTS.length))
    .filter((path) => filesIn(TESTS.slice(0, -1)).includes(TESTS + path));
  const card = closureOf(CARD);
  const isWhole =
    pathsOf("design-system", "everything").length > 0 ||
    imported.some((path) => card.has(path));
  const hasDesignSystem = isWhole || imported.length + edited.length > 0;
  const hasApp = pathsOf("app", "importers and app", "everything").length > 0;

  const suites: Selection["suites"] = [];
  if (hasDesignSystem) suites.push("design-system");
  if (hasApp) suites.push("app");
  if (isWhole) return { suites, components: "all", tests: "all" };
  if (!hasDesignSystem) return { suites, components: [], tests: [] };

  const components = [...previewsByName()].flatMap(([name, path]) => {
    const closure = closureOf(path);
    return imported.some((it) => closure.has(it)) ? [name] : [];
  });
  const tests = new Set([
    ...ALWAYS,
    ...edited,
    ...testsOf(new Set(components)),
  ]);
  if (components.length > 0) tests.add(PREVIEWS_TEST);
  return { suites, components, tests: [...tests].sort() };
};

/** What the tests run: `select.ts` tells it in `A11Y_SELECTION`. */
export const currentSelection = (): Selection =>
  process.env.A11Y_SELECTION
    ? JSON.parse(process.env.A11Y_SELECTION)
    : EVERYTHING;
