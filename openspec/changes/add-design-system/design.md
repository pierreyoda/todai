# Design: design system

## Context

- The frontend uses Svelte 5 and Tailwind 4. There is no `tailwind.config` file. `src/app.css` only imports Tailwind.
- 211 components have a `<style lang="postcss">` block with `@reference "tailwindcss"` and `@apply`.
- `shared/ui/` already has good components: `Modal`, the fields, the dropdown, `Table`, `Toaster`, the charts, and the tooltip.
- `src/lib/architecture.test.ts` checks the architecture rules at each `pnpm test`.
- The CI runs `pnpm check` and `pnpm test`. It does not run `pnpm lint` or `pnpm build`.

The file `proposal.md` contains the audit. This document refers to its numbers (A1 to A17).
The file `STYLE_GUIDE.md` contains the visual rules and all the values. The file `src/lib/shared/ui/README.md` is the catalog of all the components.
This document gives the reasons and the technical method.

## Goals

- One place contains each design decision.
- Text and controls are readable in the two themes, on all operating systems.
- A new screen uses existing components. Outside `shared/ui/`, a class only gives a placement.
- The migration has small steps. The application stays usable after each step.

## Non-goals

- Pixel identity with the current screens. Small differences are acceptable.
- A general UI library for other applications.

## Decisions

### D1. Tokens are Tailwind theme variables in one CSS file

The file `src/lib/shared/ui/theme.css` imports Tailwind and contains the tokens in an `@theme` block.
`src/app.css` imports this file. Each style block refers to it:

```css
@reference "#shared/ui/theme.css";
```

Inside `shared/`, the reference is relative, as for the other imports of the same module.
The alias `#shared/*` already exists. We tested this reference with `vite build` on a temporary copy of the project.

**This reference is necessary.** A block with `@reference "tailwindcss"` does not know our tokens.
Its `@apply bg-surface-raised` causes a build error.

| Alternative                          | Reason for the rejection                                                          |
| ------------------------------------ | --------------------------------------------------------------------------------- |
| Tokens in `src/app.css`              | `shared/` would depend on a file outside its layer, and a new alias is necessary. |
| Plain CSS variables without `@theme` | Tailwind makes no utility class. Each use needs `bg-(--color-...)`.               |
| Tokens in TypeScript                 | A build step must make the CSS. This is more than one application needs.          |
| Remove Tailwind                      | This is a rewrite of 1773 `@apply` lines.                                         |

### D2. Color tokens describe a role, not a color

There is one level of tokens. A token has a name that describes its use, and contains an `oklch` value for each theme.
We do not add a second level of primitive tokens: the Tailwind palette already gives this level.
Section 3 of `STYLE_GUIDE.md` contains the tokens and their values.

The groups are `surface-*`, `fill-*`, `line-*`, `content-*`, `accent-*`, the states, and `hue-*`.
The token `content-on-solid` is necessary, because `content-strong` is dark in the light theme.

Reasons for the values that change in the dark theme:

| Current                                           | New                 | Ratio before | Ratio after |
| ------------------------------------------------- | ------------------- | ------------ | ----------- |
| Default button, white on `fuchsia-500`            | white on `pink-600` | 3.53         | 4.54        |
| Error text `red-700` on the page                  | `red-300`           | 2.78         | 9.29        |
| Secondary text `slate-500` on the page            | `slate-400`         | 3.74         | 6.79        |
| Menu item, white on `blue-500`                    | white on `blue-600` | 3.76         | 5.26        |
| Focus `blue-500` on `slate-800` with white at 10% | `blue-400`          | 2.86         | 4.08        |

The accent is pink, by decision of the user. The current code already uses `pink` 148 times (A7).
There is no fourth text level. `slate-500` is not readable (A3), and a lighter value is too near to `content-muted`.

_Alternative:_ keep raw palette classes and write a style guide only. We reject it, because no tool can check the intention of a raw color.

### D3. Category colors are generic, and the domains select them

`LinkStatusWord.svelte` and `NotionColorDot.svelte` show the colors of Notion and GitHub.
The theme gives nine generic colors: `hue-gray`, `hue-brown`, `hue-orange`, `hue-yellow`, `hue-green`, `hue-blue`, `hue-purple`, `hue-pink`, and `hue-red`.
The module `core/integrations` connects a color of Notion to a hue. The domain `tickets` connects a GitHub state to a hue.
`shared/` does not know these names.

The user selects the colors of the tags and the chantiers. They are user data, not design decisions.
Their list stays in `src/lib/shared/ui/colorPresets.ts`.
The components continue to give them to the CSS as a custom property, for example `--tag-color` or `--bar-color`.

The progress of a chantier uses its color in three strengths: completed, almost done, and in progress.
A sprint has no color of its own. Its progress uses `accent`. The bars of Team Recap for all the tickets use `success` and `info`.

### D4. Typography has six roles

The six utilities replace the 23 current combinations (A10). Section 6 of `STYLE_GUIDE.md` contains their sizes and uses.

| Current                                                   | New            |
| --------------------------------------------------------- | -------------- |
| `text-[10px]`, `text-[11px]`, `text-[0.6875rem]`          | `text-caption` |
| `text-xs` and its variants                                | `text-small`   |
| `text-sm`, `text-sm/5`, `text-[13px]`, `text-[0.8125rem]` | `text-body`    |
| `text-sm/6`, `text-base` and its variants, `text-[15px]`  | `text-control` |
| `text-lg` and its variants                                | `text-title`   |
| `text-xl`, `text-xl/7`, `text-[22px]`                     | `text-heading` |

The headings of tables and sections currently use `text-xs`. They become `text-caption`.
The font is Inter (D15).

_Alternative:_ keep `text-xs` to `text-xl` and forbid the line height modifiers. We reject it, because the names do not give the use.

### D5. Spacing and radius keep the Tailwind names

- **Spacing:** keep the Tailwind scale. Do not add tokens. The audit shows few arbitrary spacing values, thus new names give no benefit.
- **Radius:** keep the names, limit the list to six values, and give each one a use.
  The class `rounded` and arbitrary radius values disappear.

Sections 7 and 8 of `STYLE_GUIDE.md` contain the uses.

### D6. Elevation has three levels

The levels are flat, overlay, and modal. Section 9 of `STYLE_GUIDE.md` contains their styles.

- The utility `surface-overlay` contains the overlay style. The tooltip, the dropdown, and the six custom popovers use it.
- The overlays become opaque. Today they are translucent with a blur, and their contrast depends on the content behind them.
- The shadows are tokens with a value for each theme.
- Layer order has three names: `z-raised` (10), `z-floating` (20), and `z-toast` (50).
- Modals and menus use the top layer of the browser and need no `z-index`.

### D7. Motion has three durations and two curves

Section 11 of `STYLE_GUIDE.md` contains the values.
Decorative loops, for example the loading spinner, can use their own duration.

**Reduced motion is global.** The file `base.css` contains one rule (D16).
If the user prefers reduced motion, this rule stops the animations and transitions.
A component then needs no `motion-reduce:` variant, and nobody can forget it (A14).

_Alternative:_ put `motion-reduce:` in each component. We reject it, because 51 files already do not mention it.

A state must stay visible without its animation. `LoadingState` thus always shows its text.

### D8. One focus indicator

These utilities are only for the components of `shared/ui/`. The other files use `Pressable`.

The utility `focus-ring` shows a 2 px `focus` outline with an offset of 2 px, for `:focus-visible` only.
The utility `focus-ring-inset` shows it inside the element, for rows and for elements in a container that cuts its content.
The text fields keep a ring for each focus, also with the mouse.
An error banner uses the same indicator and not a red one.

### D9. A light theme and a dark theme, with a setting

**Values.** The `@theme static` block contains the dark values. A second block replaces the colors and the shadows for the light theme:

```css
@theme static {
  --color-danger: oklch(80.8% 0.114 19.571);
}

@layer theme {
  :root {
    color-scheme: dark;
  }

  :root[data-theme="light"] {
    color-scheme: light;
    --color-danger: oklch(44.4% 0.177 26.899);
  }
}
```

A component writes `text-danger` one time, and needs no `dark:` or `light:` variant.
We tested this method, also with an opacity (`bg-danger/10`), with `vite build` on a temporary copy.

**Setting.** The user selects "System", "Light", or "Dark" on a new page, `/settings/appearance`. The default is "System".

- The module `src/lib/shell/themeState.svelte.ts` contains the state, as `sidePanelState.svelte.ts` does for the side panel.
- The value is in `localStorage`, with the key `todai:theme`. It belongs to the computer, not to a workspace.
- The module writes `light` or `dark` in the attribute `data-theme` of the root element.
- For "System", it listens to `prefers-color-scheme` and follows each change.
- It also calls `setTheme` of the Tauri window, for the title bar. For "System", it gives `null`.
  This call needs the permission `core:window:allow-set-theme` in `src-tauri/capabilities/default.json`.

**First image.** A short script in `src/app.html` sets `data-theme` before the first image.
Without it, a user of the light theme sees a dark window for a short time.

**Order of the work.** The light theme becomes available only when all components use the tokens.
A component with raw colors stays dark on a light page. Until then, the application stays dark:

1. The first pull request sets `"theme": "Dark"` on the window in `src-tauri/tauri.conf.json`. This corrects the defect A1 immediately.
2. The preview page has a theme selector. Developers can thus check each migrated component in the two themes.
3. The last step adds the setting and removes `"theme": "Dark"`.

| Alternative                                    | Reason for the rejection                                                                  |
| ---------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `dark:` variants in the components             | Each component contains each color two times. The audit shows the risk (A1).              |
| `prefers-color-scheme` only, without a setting | The user cannot select a theme that is different from the operating system.               |
| The CSS function `light-dark()`                | Its result depends on the version of the system web view, and the build tool converts it. |
| Setting in the SQLite database                 | The value arrives after the first image, and it changes with the workspace.               |

### D10. A complete component catalog, and classes for placement only

**The rule.** Outside `shared/ui/`, a class only gives the placement of an element. The components give the appearance.
Today, the `@apply` lines outside `shared/ui/` contain 3554 appearance classes and 2526 placement classes, in 166 files (A17).
`src/lib/shared/ui/README.md` contains the exact list of the permitted classes.

**The catalog.** `src/lib/shared/ui/README.md` lists all the components, with their level, props, and states.
It also connects each of the 201 current components outside `shared/ui/` and the routes to the catalog. No current screen thus needs a permanent exception.

**Components without a current use.** The user decided to create them now, to prepare the future features.
Their status is "Future". The preview page is their only use at first. It proves that each one works in the two themes.
Create them after the components that the migration needs. The first real use can still change their API.

**Charts.** The change `chantier-donut` already added `DonutChart` and `ChartLegend`, with the package `d3-shape`.
The catalog contains them. Another type of chart still needs its own decision.

**Levels.** The components are in one folder for each level: `behaviors/`, `atoms/`, `wrappers/`, `molecules/`, and `organisms/`.
A level imports only the levels before it, and itself. The architecture test checks this rule.
The import paths change, for example `#shared/ui/atoms/Button.svelte`. All the files move in the same step, before their migration.

**API.** `variant` gives the intention, `size` the size, and `tone` the state. No component accepts a palette color.
The prop `class` accepts placement classes only.

**Composite controls.** `Pressable` replaces the raw `<button>` elements of the rows, cards, and days (A9).
It gives the focus, the hover, and the selected state. Its content is free.

Equivalence for `Button`:

| Current                                                           | New                                                  |
| ----------------------------------------------------------------- | ---------------------------------------------------- |
| default style, `fuchsia`                                          | `primary`                                            |
| `style="outline"`, and `color="zinc"` (10 uses)                   | `secondary`                                          |
| `style="plain"`                                                   | `ghost`, or `IconButton` if it contains only an icon |
| `color="red"` (5 uses)                                            | `danger`                                             |
| `color="amber"`, `size="xl"` (1 use, `WorkspacePathField.svelte`) | `primary`, `lg`                                      |
| size `regular`                                                    | `md`                                                 |

The state "pending" sets `aria-busy`, keeps the width of the button, and prevents a second click.

| Alternative                                                        | Reason for the rejection                                                               |
| ------------------------------------------------------------------ | -------------------------------------------------------------------------------------- |
| Create a component only when a second use appears                  | This was the first proposal. The user prefers a complete set before the next features. |
| Permit `<style>` blocks with tokens outside `shared/ui/`           | Two screens can still give two appearances to the same element.                        |
| Remove the placement classes also, and use only `Stack` and `Grid` | Each special layout would need a new prop. The placement classes are clear and local.  |
| One folder without levels                                          | It would contain more than 100 files.                                                  |

### D11. Preview page inside the application

The route `src/routes/design-system/` shows the tokens and each shared component in each state.
A side panel lists the components by level. A search finds them by name, and also finds the parts that a preview shows.
Each component has its own address, for example `/design-system?component=atoms/Button`. One page shows all of them.
The tests use `?only=atoms/Button`, which shows one component without the panel.
The page has a selector for the theme. It exists only in development. Its `+page.ts` loads the content only if `import.meta.env.DEV` is true.
In production, the route gives the normal "not found" page.
The page imports only `shared/` and makes no backend call. It thus opens in a browser with `pnpm dev`, without Tauri.

| Alternative                 | Reason for the rejection                                                                               |
| --------------------------- | ------------------------------------------------------------------------------------------------------ |
| Storybook                   | Many dependencies and a second build configuration. We can add it later if the page is not sufficient. |
| Histoire                    | New dependencies and a second build configuration, for the same result.                                |
| Markdown documentation only | It shows no real state and becomes incorrect with time.                                                |

The visual rules are in `STYLE_GUIDE.md`, at the root of the repository.
A short section "Design system" in `ARCHITECTURE.md` gives the technical rules and a link to the guide.
A comment next to each token in `theme.css` gives its use.

### D12. A test applies the rules

A new test, `src/lib/designSystem.test.ts`, reads the source files, as `architecture.test.ts` does.
It runs in the CI with `pnpm test`. It rejects these items in the `.svelte`, `.css`, and `.ts` files of `src/`:

1. Classes and variables of the Tailwind palette (`text-slate-400`, `var(--color-pink-400)`), and `white` or `black` colors.
2. Literal colors (`#d4a27f`, `rgb(...)`).
3. Arbitrary text sizes and radius values (`text-[13px]`).
4. `dark:` variants, and each use of `prefers-color-scheme` outside `themeState.svelte.ts` and `src/app.html`.
5. Outside `shared/ui/`: each class that is not in the list of placement classes, also in the prop `class` of a component.
6. Outside `shared/ui/`: each `<style>` block, and each raw element that `src/lib/shared/ui/README.md` forbids.

Rules 5 and 6 need no list of exceptions. Only the temporary migration list exists.
The test finds the classes in the attribute `class`, also in its arrays and objects. It rejects a class name that the code builds from parts.

The `.ts` files are necessary, because `tooltip.ts` contains class names.
The test ignores `theme.css`, the test files, the fixtures of the tests, and the user colors in `src/lib/shared/ui/colorPresets.ts`.

It also calculates the contrast ratio of the approved pairs of tokens from `theme.css`, for the two themes.
It fails if a color token has no value for the light theme.

**The migration uses a list that only becomes shorter.** The list contains the files that are not migrated.
If a file in the list no longer breaks a rule, the test fails.
The last step of the migration removed this list.
The developer then removes the file from the list.
A new file is never in the list. New code thus follows rules 1 to 4 from the first day.
Rules 5 and 6 start for the new files after step 4 of the migration, when the components exist.

**After the migration,** `theme.css` removes the default palette with `--color-*: initial`.
A raw palette color in `@apply` then stops the build. We confirmed the error on a temporary copy:
`Cannot apply unknown utility class 'text-slate-400'`.
The test stays necessary. Tailwind ignores an unknown class in the markup without an error, and the CI does not run the build.

| Alternative               | Reason for the rejection                                                       |
| ------------------------- | ------------------------------------------------------------------------------ |
| Biome built-in rules only | No rule in the current configuration compares the class names with our tokens. |
| Biome plugin (GritQL)     | It has no list that becomes shorter. The CI does not run `pnpm lint`.          |
| Stylelint                 | A second lint tool, and it does not read the class names in the markup.        |
| Code review only          | The audit shows that this is not sufficient.                                   |

**Lint rules (description only).** This change does not modify `biome.json`. The design system needs two things from it:

- `css.parser.tailwindDirectives` stays `true`, because `theme.css` uses `@theme` and `@utility`.
- `style/noHexColors` agrees with rule 2. The configuration does not use it today. If we add it, it must ignore `colorPresets.ts`.

### D13. No responsive variants below the window width

The minimum width of the window is 800 px, and the `sm:` breakpoint is 640 px. The `sm:` styles thus always apply (A15).
The migration keeps the `sm:` value and removes the other one.

### D14. Automatic checks prevent the readability defects

The defect A1 had one cause: a component read the theme of the operating system, and the page did not.
No check looked at this combination. Four checks now prevent this type of defect:

| Check                                    | Defect that it stops                                     | Where            |
| ---------------------------------------- | -------------------------------------------------------- | ---------------- |
| Rule 4 of D12                            | A component that reads the theme of the operating system | `pnpm test`      |
| Contrast of the approved pairs of tokens | A token with an incorrect value                          | `pnpm test`      |
| Types of the props                       | A variant or a color that does not exist                 | `pnpm check`     |
| `axe-core` on the preview page           | An incorrect pair in the real render                     | `pnpm test:a11y` |
| Keyboard tests                           | An action that needs a mouse                             | `pnpm test:a11y` |

**The calculation is a standard.** WCAG 2.2 defines the relative luminance and the contrast ratio. The minimums are criteria 1.4.3 and 1.4.11.
`axe-core`, Lighthouse, and the browser tools use the same formula. APCA is a different method, but it is not a part of WCAG 2.2.

**Comments in the code.** The reader of a color must know why it cannot change freely. `theme.css` starts with this comment:

```css
/*
 * Contrast: these colors obey WCAG 2.2, level AA (https://www.w3.org/TR/WCAG22/).
 * - 1.4.3 Contrast (Minimum): 4.5:1 for text.
 * - 1.4.11 Non-text Contrast: 3:1 for focus indicators and icons of controls.
 * Ratio: (L1 + 0.05) / (L2 + 0.05). L1 is the relative luminance of the lighter color.
 * `designSystem.test.ts` checks each approved pair in the two themes.
 */
```

The function that calculates the ratio in the test has a comment with a link to the definition in WCAG 2.2.
WCAG accepts 3:1 for large text. We use 4.5:1 for all text, because this rule is simpler and stricter.

**The render check.** `pnpm test:a11y` opens the preview page with Playwright, in WebKit, and starts `axe-core`.
It uses the two themes of the application and the two themes of the operating system: four combinations.
A violation stops the CI. `axe-core` cannot decide some cases, for example a gradient. The test lists them for a manual check.
`axe-core` checks the contrast of text only. The token test covers the focus indicator and the icons.

This check needs two development packages, `@playwright/test` and `@axe-core/playwright`. The application does not contain them.

**The CI also runs `pnpm lint` and `pnpm build`.** Today it runs only `pnpm check` and `pnpm test`.
The build stops on an unknown class in `@apply`.

_Alternative:_ examine the screens manually only. We reject it, because nobody saw the defect A1 before the audit.
A manual check of the real application stays necessary one time for each migrated module.

### D15. Inter is the font, with local files

**Comparison.** We looked at applications with a similar function:

| Application                  | Font of the interface                                                          |
| ---------------------------- | ------------------------------------------------------------------------------ |
| Linear                       | Inter. Its website loads `InterVariable`.                                      |
| Notion                       | `NotionInter`, its own version of Inter                                        |
| Notes and Reminders of Apple | San Francisco, the system font. Its license limits its use to Apple platforms. |

Linear and Notion show dense lists and short texts, as todai does. Inter is made for small text on a screen.
It also has figures with a constant width, for the dates and the counters.
Inter gives the same result on macOS, Windows, and Linux. The system font does not.

**License.** Inter uses the SIL Open Font License 1.1. It permits commercial use and distribution in an application, free or sold.
The license does not permit the sale of the font alone. The text of the license must stay with the files.

**Files.** The folder `src/lib/shared/ui/fonts/` contains the files of the official version 4.1, without a change:

- `InterVariable.woff2` (352 KB) and `InterVariable-Italic.woff2` (388 KB). Each file contains all the weights.
- `LICENSE.txt`, the text of the license.

**Order of the sources.** The browser uses the first source that works:

1. The local file.
2. The file of Google Fonts.
3. The system font.

```css
@font-face {
  font-family: "Inter";
  font-style: normal;
  font-weight: 100 900;
  font-display: swap;
  src:
    url("./fonts/InterVariable.woff2") format("woff2"),
    url("https://fonts.gstatic.com/s/inter/v21/UcCo3FwrK3iLTcviYwYZ8UA3.woff2")
    format("woff2");
}
```

The browser sends no request to Google if the local file works. The application thus stays usable offline, and it stays private.
Do not use the `<link>` element of Google Fonts: it sends a request at each start.
The file of Google contains only the Latin characters. The address contains a version, thus check it when the font changes.
If the application gets a content security policy later, `font-src` must permit `https://fonts.gstatic.com`.

The code font stays the system monospace font. It appears only in Markdown and in file paths.

| Alternative                          | Reason for the rejection                                                         |
| ------------------------------------ | -------------------------------------------------------------------------------- |
| System font                          | The result is different on each operating system.                                |
| Google Fonts only                    | The application needs the network, and Google receives a request from each user. |
| Package `@fontsource-variable/inter` | The files are not directly in the project, and it adds a dependency.             |

### D16. Base styles above the reset of Tailwind

**A reset already exists.** `@import "tailwindcss"` includes Preflight. It removes the margins, the borders, the list styles, and the sizes of the titles.
We keep it. A second reset, for example `normalize.css`, would repeat the same rules. Do not add one.

`base.css` is not a reset. It starts with this comment:

```css
/*
 * Reset: Tailwind Preflight, included by `@import "tailwindcss"`. Do not add another reset.
 * See https://tailwindcss.com/docs/preflight.
 * This file only adds the default styles of todai above it.
 */
```

Preflight removes the styles of the browser, but it does not give the styles of todai.
The new file `src/lib/shared/ui/base.css` gives them, in `@layer base`. Only `src/app.css` imports it:

| Subject               | Rule                                                                        |
| --------------------- | --------------------------------------------------------------------------- |
| Page                  | `surface-page` background, `content` text, Inter, size `text-body`          |
| Text render           | Smooth font on macOS, and no artificial bold or italic                      |
| Titles and paragraphs | `text-wrap: balance` for titles, `text-wrap: pretty` for paragraphs         |
| Long words            | They break and do not go out of their container                             |
| Controls              | Pointer cursor on active buttons, "not allowed" cursor on disabled controls |
| Focus                 | `focus-ring` as the default for each element                                |
| Selected text         | `accent-solid` background, `content-on-solid` text                          |
| Scroll bars           | Thin, with `line-strong`. The page itself does not bounce                   |
| Search field          | No native clear button. `SearchField` has its own                           |
| Reduced motion        | The global rule of D7                                                       |

- The rules use `:where()`. Their specificity is thus zero, and a component can always replace them.
- `base.css` contains only element selectors, and no class.
- The default focus is a protection: a new element without a style still has a visible focus.

_Alternative:_ put these rules in each component. We reject it, because one omission makes the interface different.

### D17. Everything works with the keyboard only

**The rule.** The user can do each action of the application with the keyboard only. No action needs a mouse, a hover, or a drag.
WCAG 2.2 already asks for most of this rule:

| Criterion                 | Content                                            |
| ------------------------- | -------------------------------------------------- |
| 2.1.1 Keyboard            | Each function works with the keyboard              |
| 2.1.2 No Keyboard Trap    | The focus can always leave an element              |
| 2.4.3 Focus Order         | The order of the focus is logical                  |
| 2.4.7 Focus Visible       | The user sees the focus                            |
| 2.4.11 Focus Not Obscured | Another element does not completely hide the focus |
| 2.5.7 Dragging Movements  | Each drag has an alternative with simple clicks    |

**Current state.** The base is good. The tickets and the board cards already move with Space and the arrows.
The people of Team Recap move with Alt and the arrows.
The menus, the date picker, and the tabs of the Markdown editor use the arrows.
The keyboard support of a drag is not sufficient for criterion 2.5.7. Each drag also needs an action in a menu.
For example, no menu action moves a ticket to the column "Doing" of the board today.
The order of the statuses and the order of the people in Team Recap also have no such action.

**Keys.** Section 2.4 of `src/lib/shared/ui/README.md` gives the keys of each interactive component. They follow the ARIA Authoring Practices Guide.
We do not invent a key if a pattern exists. The key F6 for the messages is our own decision, because the guide has no pattern for them.

**Focus.** When a floating element closes, the focus goes back to its trigger.
If the user deletes an element, the focus goes to the next element, or to the previous one if there is no next element.
After a change of page, the focus goes to the title of the page.

**Tests.** `axe-core` does not press a key, thus it cannot check this rule. `pnpm test:a11y` contains two other groups of tests:

- One test for each interactive component, on the preview page. It uses the keys of the table, without a mouse.
- Some complete paths in the application, with a simulated backend: create, complete, move, and delete a ticket; change the page; write a note.

**macOS.** The system web view can ignore the links and the buttons with the Tab key. This depends on a system setting.
The tests in Playwright do not prove the result in Tauri. The first keyboard task thus checks it in the real application.

**Not in this change:** the shortcuts that make the work faster, and `CommandPalette`. They have their own OpenSpec change.

| Alternative                               | Reason for the rejection                                                 |
| ----------------------------------------- | ------------------------------------------------------------------------ |
| Check the keyboard only at the end        | A correction is then necessary in many components at the same time.      |
| Use a library of components without style | It would replace components that already work, for example the dropdown. |

## Accessibility

- The target is WCAG 2.2 level AA.
- These rules apply to the two themes. If a color decision and a contrast rule disagree, the contrast rule wins.
- Text has a contrast of 4.5:1 or more. The focus indicator and the icons of controls have 3:1 or more.
- Disabled controls are an exception, as in WCAG.
- The color of a tag or a chantier is never the color of a text.
  `TicketPanelFilters.svelte` and `TicketsEmptyState.svelte` do this today.
- A state never uses color alone. A badge has text, and an invalid field has a message.
- `IconButton` requires a `label`. TypeScript rejects a use without it.
- A target has a size of 24 by 24 px, or the spacing that WCAG 2.5.8 accepts instead.
- Each action works with the keyboard only (D17).
- The current support of forced colors in `Button`, `FieldCheckbox`, and the dropdown stays.

## Migration plan

Each step is one or more pull requests. The file `tasks.md` contains the details.

1. **Correct the defects.** Force the dark theme and correct the three error messages. This step needs no token.
2. **Add the base.** Add `theme.css`, the test with its complete list, and the preview page. The screens do not change.
3. **Migrate `shared/ui/`.** Start with `Button`, and replace its old props in all the files at the same time.
4. **Add the new components,** level by level: behaviors, atoms, wrappers, molecules, then organisms.
5. **Migrate the layers from low to high:** `core`, `domains`, `shell`, then `routes`. Use one pull request for each module.
   At the same time, add the components with the status "Future" in separate pull requests.
6. **Close.** Remove the old props, the empty list, and the default palette.
7. **Add the light theme.** Add the setting, and stop forcing the dark theme.

The default palette and the tokens exist together until step 6. Each step can thus be reverted alone.
The user sees only the dark theme until step 7.
A migrated file uses the new reference. The other files keep `@reference "tailwindcss"` and do not change.

## Risks

| Risk                                                                                        | Reduction                                                                                      |
| ------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------- |
| Conflicts with the features in progress                                                     | Keep one module in each pull request.                                                          |
| Involuntary visual changes                                                                  | Compare the preview page and the migrated screens before and after.                            |
| A "Future" component does not agree with the real need                                      | Keep its API small. The first feature that uses it can change it.                              |
| The catalog delays the features                                                             | Create the "New" components first. The "Future" components are independent pull requests.      |
| The migration stops in the middle                                                           | The list in the test shows the remaining work, and new code already follows the rules.         |
| The names `--transition-duration-*` and `--z-index-*` are not in the Tailwind documentation | They work with version 4.3.5. If they disappear, replace them with `@utility`.                 |
| The dark window theme does not work on some Linux systems                                   | The migration removes the `dark:` variants, and thus the dependency.                           |
| The Gantt mode adds new styles at the same time                                             | If this change merges first, the Gantt mode uses the tokens. If not, its files enter the list. |

## Decisions of the user

- The application has a light theme and a dark theme.
- Pink replaces fuchsia. It is the only accent color.
- A complete style guide in Markdown is a part of this change.
- The text follows the color decisions, with the minimum contrast of WCAG AA.
- The preview page is not in the production application for now.
- A complete component catalog exists before the next features, also for components without a current use.
- Outside `shared/ui/`, a class only gives a placement. Padding is a part of the appearance.
- Outside `shared/ui/`, style blocks and raw text or control elements are not permitted.
- Each component level has its own folder.
- A new user sees the theme of the operating system.
- Automatic checks prevent the readability defects.
- Inter is the font. The project contains its files, and Google Fonts is the fallback.
- Comments in the code explain the influence of WCAG 2.2.
- The application has common base styles, above the reset of Tailwind.
- Each action works with the keyboard only. `CommandPalette` comes later, in its own specification.

## Open questions

There is no open question. The team can still change a decision during the review.
