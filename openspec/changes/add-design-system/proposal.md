# Add a design system

This specification comes from pull request 7 of the repository `2tech2orga`.
The decisions are the same. The numbers, the names, and the lists describe the current code of todai.

## Why

The application has a UI kit in `src/lib/shared/ui/`, but no shared design decisions.
Each component selects its own colors, text sizes, and borders from the full Tailwind palette.
The same element thus has different styles on different screens, and some text is not readable.

The audit below gives the measured facts at commit `7c35f3c`.
The section "Audit commands" gives the command for each number.

### Readability defects

- **Buttons depend on the theme of the operating system (A1).** The page background is always `slate-900`.
  `Button.svelte` uses `dark:` variants, and Tailwind connects these variants to `prefers-color-scheme`.
  If the operating system uses its light theme, the `outline` and `plain` styles show `zinc-950` text on `slate-900`.
  The contrast ratio is then 1.11:1. 153 of the 216 buttons use these styles.
  Some of them replace the text color with their own class.
  This result comes from the source and the compiled CSS. Nobody has yet confirmed it in the running application.
- **Three error messages are not readable (A2).** They use `text-red-700` on `slate-900`, with a ratio of 2.78:1.
- **Secondary text is too dark (A3).** `text-slate-500` occurs 37 times, with a ratio of 3.74:1 on `slate-900`.
- **The default button is too light (A4).** It shows white text on `fuchsia-500`, with a ratio of 3.53:1.

WCAG 2.2 level AA requires 4.5:1 for text of these sizes.

### Inconsistencies

| ID  | Subject                 | Measure                                                                                             |
| --- | ----------------------- | --------------------------------------------------------------------------------------------------- |
| A5  | Raw palette colors      | 989 uses of 75 different colors, outside `Button.svelte`. 192 files use the palette.                |
| A6  | Neutral colors          | Three families: `slate` (494), `zinc` (14), `gray` (11).                                            |
| A7  | Accent color            | `pink` (148) for links and icons, but `fuchsia` for the default button and the date picker.         |
| A8  | `Button` colors         | 23 colors exist. The application uses 4 of them.                                                    |
| A9  | Raw `<button>` elements | 41 files outside `Button.svelte`. 31 of them are outside `shared/ui/`.                              |
| A10 | Text sizes              | 23 combinations of size and line height. 79 uses have an arbitrary size, for example `text-[13px]`. |
| A11 | Translucent white       | 16 values for borders and rings, 10 values for backgrounds.                                         |
| A12 | Copied card style       | 22 files contain the same `rounded-xl bg-white/3` surface.                                          |
| A13 | Copied link style       | 15 copies of the same underlined pink link.                                                         |
| A14 | Motion                  | 51 of the 77 files with motion do not mention the reduced motion preference.                        |
| A15 | Dead responsive styles  | 27 `sm:` variants in 10 files. The window is always wider than this breakpoint (800 px minimum).    |

**Appearance outside the UI kit (A17).** In 166 files outside `shared/ui/`, the `@apply` lines contain 3554 classes for the appearance.
They contain only 2526 classes for the placement. The domains thus make most of the design decisions.

These differences also make new features slower: each new screen must make the same decisions again.

## What changes

- Add semantic design tokens for color, typography, radius, elevation, motion, and layer order.
- Put the tokens in one file, `src/lib/shared/ui/theme.css`.
- Add a light theme and a dark theme, with a setting: System, Light, or Dark.
- Add a complete style guide in Markdown: colors, accent, contrast, fonts, shapes, depth, icons, and motion.
- Reduce `Button` to four variants and four sizes that have a meaning.
- Add a complete component catalog, from the atoms to the page wrappers. It has 150 entries, and 26 of them prepare future features.
- Permit classes outside `shared/ui/` only for the placement of the elements.
- Add one focus indicator and one rule for reduced motion.
- Use the font Inter, with local files.
- Add common base styles above the reset of Tailwind.
- Add a preview page for developers, which shows each shared component in each state.
- Add an automatic test that rejects raw colors and other values outside the tokens.
- Add a contrast check of the real render, in the two themes.
- Migrate the current components in small pull requests.

**Visible changes:** the default button and the date picker change from fuchsia to pink.
The darkest secondary text becomes lighter. Menus and popovers become opaque.
Some sizes and borders change by a small quantity. The light theme and its settings page are new.
The font changes from the system font to Inter.
At first, the application follows the operating system. A user with a light operating system thus gets the light theme.

**Breaking changes:** none for the users. In the code, the props `style` and `color` of `Button` become `variant`.
The import paths of the shared components change, because each level has its folder.

## Out of scope

- More themes, a high contrast theme, or an accent color that the user selects.
- The preview page in the production application.
- A new layout, a new navigation, or a redesign of a screen.
- A new icon set.
- A published package, a Figma library, or an external UI library.
- The colors that the user selects for the tags and the chantiers. They are user data.
- The configuration of Biome. The document `design.md` only describes the rules that the design system needs.

## Impact

- **Specifications:** one new capability, `design-system`.
- **Code:** `src/app.css`, `src/lib/shared/ui/`, and the 211 components that contain `@reference "tailwindcss"` (A16).
- **Tauri:** a temporary window property, `theme`, and the new permission `core:window:allow-set-theme`.
- **Settings:** one new page, `/settings/appearance`. The value stays in `localStorage`.
- **Documentation:** the new file `STYLE_GUIDE.md`, and a new section in `ARCHITECTURE.md`.
- **Dependencies:** no new package in the application. The project contains the files of Inter (740 KB) and their license. Two development packages for the render check: `@playwright/test` and `@axe-core/playwright`.
- **CI:** new steps for `pnpm lint`, `pnpm build`, and `pnpm test:a11y`.
- **Data:** no migration and no change of the Rust commands.
- **Other work:** the Gantt mode is a possible future feature. It has no specification in this repository, and it does not block this change.

## Audit commands

Run this block from the root of the repository. It uses `bash`, `grep`, and standard tools only.
The output shows one label for each number of the tables above.

```bash
bash <<'EOF'
P='(slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)-[0-9]{2,3}'
S='--include=*.svelte --include=*.css --include=*.ts'
V='--include=*.svelte'
B='--exclude=Button.svelte'
MOTION='transition|animation:|animate-'
n() { printf '%s: %s\n' "$1" "$(wc -l | tr -d ' ')"; }

grep -rhoE $V 'style="(outline|plain)"' src | n 'A1 outline and plain buttons'
grep -rhoE $V '<(Button|ConfirmButton)( |$)' src | n 'A1 all buttons'
grep -rnE 'custom-variant|color-scheme' src | n 'A1 theme overrides'
grep -rhoE $V 'text-red-700' src | n 'A2 text-red-700'
grep -rhoE $V 'text-slate-500' src | n 'A3 text-slate-500'
grep -nE 'color = "' src/lib/shared/ui/Button.svelte
grep -rhoE $S $B "$P" src | n 'A5 color uses'
grep -rhoE $S $B "$P" src | sort -u | n 'A5 different colors'
grep -rlE $S "$P" src | n 'A5 files'
echo 'A6 and A7:'
grep -rhoE $S $B '(slate|gray|zinc|pink|fuchsia)-[0-9]+' src | cut -d- -f1 | sort | uniq -c
grep -E '^  "?[a-z/]+"?: \[' src/lib/shared/ui/Button.svelte | n 'A8 button colors'
grep -rhE $V -A8 '<(Button|ConfirmButton)( |$)' src | grep -oE ' color="[a-z]+"' | sort -u
grep -rlE $V '^ *<button' src | grep -v 'ui/Button.svelte' | n 'A9 files'
grep -rlE $V '^ *<button' src | grep -v 'shared/ui/' | n 'A9 files outside shared/ui'
grep -rhoE $V 'text-(xs|sm|base|lg|xl)(/[0-9]+)?|text-\[[0-9][^]]*\]' src | sort -u | n 'A10 combinations'
grep -rhoE $V 'text-\[[0-9][^]]*\]' src | n 'A10 arbitrary sizes'
grep -rhoE $V '(border|ring|divide)-white/[0-9.]+' src | sort -u | n 'A11 borders and rings'
grep -rhoE $V 'bg-white/[0-9.]+' src | sort -u | n 'A11 backgrounds'
grep -rlE $V 'rounded-xl bg-white/3 ' src | n 'A12 files'
grep -rhoE $V 'text-pink-(300|400)[^;]*underline [^;]*underline-offset-2' src | n 'A13 links'
grep -rlE $V "$MOTION" src | n 'A14 files with motion'
grep -rlE $V "$MOTION" src | xargs grep -LE 'motion-reduce|motion-safe|prefers-reduced' | n 'A14 without reduced motion'
grep -rhoE $V '(^|[ "])sm:' src | n 'A15 sm: variants'
grep -rlE $V '(^|[ "])sm:' src | n 'A15 files'
grep -nE 'minWidth' src-tauri/tauri.conf.json
grep -rl $V '@reference "tailwindcss"' src | n 'A16 files'
EOF
```

In A8, the fourth color is `fuchsia`, the default value of the prop `color`.
In A9, the 31 files outside `shared/ui/` are a part of the 41 files.
In A14, a file can receive the reduced motion rule from a parent. The number is thus an upper limit.

This command counts the classes outside `shared/ui/` (A17):

```bash
node --input-type=module <<'EOF'
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";
const placement = /^-?(flex(-(1|row|col|wrap|nowrap|auto|none|initial|row-reverse|col-reverse))?|inline-flex|grid|inline-grid|block|inline|inline-block|contents|hidden|flow-root|(justify|items|self|content|place)-.+|gap(-[xy])?-.+|space-[xy]-.+|grid-(cols|rows|flow)-.+|(col|row)-(span|start|end|auto).*|auto-(cols|rows)-.+|order-.+|grow(-0)?|shrink(-0)?|basis-.+|m[xytrblse]?-.+|relative|absolute|fixed|sticky|static|(inset|top|right|bottom|left|start|end)(-[xy])?-.+|z-.+|(min-|max-)?[wh]-.+|size-.+|overflow-.+|isolate|aspect-.+)$/;
let placed = 0, styled = 0;
const files = new Set();
for (const file of execSync("git ls-files 'src/*.svelte'").toString().trim().split("\n")) {
  if (file.includes("shared/ui/")) continue;
  for (const [, classes] of readFileSync(file, "utf8").matchAll(/@apply([^;]*);/g))
    for (const token of classes.trim().split(/\s+/)) {
      const name = token.replace(/!$/, "").replace(/^.*:(?![^[(]*[\])])/, "");
      if (placement.test(name)) placed += 1;
      else { styled += 1; files.add(file); }
    }
}
console.log({ placement: placed, appearance: styled, files: files.size });
EOF
```

This command calculates the contrast ratios (A1 to A4) from the installed Tailwind palette:

```bash
node --input-type=module <<'EOF'
import { readFileSync } from "node:fs";
const css = readFileSync("node_modules/tailwindcss/theme.css", "utf8");
const colors = { white: [1, 0, 0] };
for (const [, name, l, c, h] of css.matchAll(/--color-([a-z]+-\d+): oklch\(([\d.]+)% ([\d.]+) ([\d.]+)\)/g))
  colors[name] = [l / 100, +c, +h];
const luminance = ([L, C, H]) => {
  const a = C * Math.cos((H * Math.PI) / 180), b = C * Math.sin((H * Math.PI) / 180);
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
  const [red, green, blue] = [
    4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
    -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
    -0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s,
  ].map((x) => Math.min(1, Math.max(0, x)));
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
};
for (const [text, surface] of [["zinc-950", "slate-900"], ["red-700", "slate-900"], ["slate-500", "slate-900"], ["white", "fuchsia-500"]]) {
  const [dark, light] = [luminance(colors[text]), luminance(colors[surface])].sort((x, y) => x - y);
  console.log(`${text} on ${surface}: ${((light + 0.05) / (dark + 0.05)).toFixed(2)}`);
}
EOF
```
