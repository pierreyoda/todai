import { describe, expect, it } from "vitest";
import { filesIn } from "../../tests/a11y/selection/graph";
import { EVERYTHING, selectionOf } from "../../tests/a11y/selection/selection";

/* What the accessibility tests run for a change: `tests/a11y/selection` holds the rules. */

const UI = "src/lib/shared/ui";

describe("the selection of the accessibility tests", () => {
  it.each([
    ["the documentation", ["README.md", "openspec/changes/a/design.md"]],
    ["the backend", ["src-tauri/src/lib.rs"]],
    ["a unit test", [`${UI}/behaviors/menu.svelte.test.ts`]],
    ["no file", []],
  ])("runs nothing for %s", (_, changed) => {
    expect(selectionOf(changed).suites).toEqual([]);
  });

  it.each([
    "package.json",
    "pnpm-lock.yaml",
    "playwright.config.ts",
    ".github/workflows/tests.yml",
    "src/app.css",
    "src/routes/+layout.svelte",
    `${UI}/theme.css`,
    "tests/a11y/axe.ts",
    "tests/a11y/preview.ts",
    "a-file-without-a-rule",
    // Around each preview
    `${UI}/wrappers/Stack.svelte`,
  ])("runs everything for %s", (path) => {
    expect(selectionOf([path])).toEqual(EVERYTHING);
  });

  it("runs only the application for a page or its tests", () => {
    for (const path of [
      "src/lib/domains/recap/ui/TeamView.svelte",
      "src/routes/backlog/+page.svelte",
      "tests/a11y/app/palette.a11y.ts",
      "tests/a11y/screens.a11y.ts",
    ])
      expect(selectionOf([path])).toEqual({
        suites: ["app"],
        components: [],
        tests: [],
      });
  });

  it("runs a component, those that contain it, and their tests", () => {
    const { suites, components, tests } = selectionOf([
      `${UI}/atoms/Button.svelte`,
    ]);
    expect(suites).toEqual(["design-system", "app"]);
    expect(components).toContain("atoms/Button");
    expect(components).toContain("organisms/ConfirmDialog");
    expect(components).not.toContain("atoms/Badge");
    expect(tests).toEqual(
      expect.arrayContaining([
        "atoms/Button.a11y.ts",
        "organisms/ConfirmDialog.a11y.ts",
        // Has the names of what it opens in a list
        "organisms/floating.a11y.ts",
        "previews.a11y.ts",
        "designSystem.a11y.ts",
      ]),
    );
    expect(tests).not.toContain("atoms/Slider.a11y.ts");
  });

  it("goes through what isn't a component", () => {
    expect(selectionOf(["src/lib/core/time/days.ts"]).components).toContain(
      "organisms/FieldDate",
    );
  });

  it("runs an edited test, and not the previews", () => {
    expect(selectionOf(["tests/a11y/atoms/Slider.a11y.ts"])).toEqual({
      suites: ["design-system"],
      components: [],
      tests: ["atoms/Slider.a11y.ts", "designSystem.a11y.ts", "fonts.a11y.ts"],
    });
  });

  it("finds the component of each test", () => {
    const previews = filesIn("src/routes/design-system/previews").filter(
      (path) => path.endsWith(".preview.svelte"),
    );
    const { components, tests } = selectionOf(previews);
    expect(components).toHaveLength(previews.length);
    expect(tests).toEqual(
      filesIn("tests/a11y")
        .filter((path) => path.endsWith(".a11y.ts"))
        .map((path) => path.replace("tests/a11y/", ""))
        .filter((path) => !/^app\/|^screens/.test(path)),
    );
  });
});
