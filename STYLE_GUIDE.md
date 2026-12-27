# todai style guide

This guide gives the visual rules of the application: colors, accent, text, shapes, depth, icons, and motion.
The components that apply these rules are in [the component catalog](src/lib/shared/ui/README.md).

The file `src/lib/shared/ui/theme.css` contains the same values as tokens. Change the two files in the same pull request.

Some rules have the mark **(review)**. No test checks them. The reviewer checks them in each pull request.

## 1. Identity

The icon of todai is a pink lighthouse in the night. The interface follows the same idea:

- **Calm surfaces.** Surfaces are neutral blue-gray tones. They do not attract attention.
- **One light.** Pink is the only accent. It shows the user where to look or what to do.
- **Soft shapes.** Corners are round, borders are thin, and shadows are rare.
- **Dense but readable.** Text is small, because the screen shows many tickets. Its contrast is thus always sufficient.

## 2. Themes

The application has a dark theme and a light theme. The user selects one of three values in the settings:

| Value            | Result                                                  |
| ---------------- | ------------------------------------------------------- |
| System (default) | The theme of the operating system, also when it changes |
| Light            | Always the light theme                                  |
| Dark             | Always the dark theme                                   |

- The two themes have the same layout, sizes, shapes, and components. Only the color values and the shadows change.
- Do not write a style for one theme only. Use a token, and the token changes with the theme.

## 3. Colors

The columns "Dark" and "Light" give the name in the Tailwind 4 palette and the approximate hexadecimal value.
In the components of `shared/ui/`, use only the name of the token, for example `bg-surface-page` or `text-content-muted`.
Outside `shared/ui/`, do not use these classes. Use the components of the catalog and their props.

### 3.1 Surfaces

| Token            | Dark                             | Light                 | Use                             |
| ---------------- | -------------------------------- | --------------------- | ------------------------------- |
| `surface-page`   | `slate-900` `#0f172b`            | `slate-50` `#f8fafc`  | Page background                 |
| `surface-panel`  | 55% `slate-900`, 45% `slate-950` | `slate-100` `#f1f5f9` | Side panel                      |
| `surface-raised` | `slate-800` `#1d293d`            | `white` `#ffffff`     | Modals, menus, popovers, toasts |
| `backdrop`       | `slate-950` at 60%               | `slate-950` at 40%    | Layer behind a modal            |

### 3.2 Fills and lines

These tokens are translucent. They thus work on each surface.
Do not add an opacity to them: write `bg-fill`, not `bg-fill/50`.

| Token         | Dark         | Light              | Use                                     |
| ------------- | ------------ | ------------------ | --------------------------------------- |
| `fill-subtle` | white at 3%  | `slate-950` at 3%  | Cards                                   |
| `fill`        | white at 5%  | `slate-950` at 5%  | Fields, hover of a row                  |
| `fill-strong` | white at 10% | `slate-950` at 10% | Hover of a control, selected item       |
| `line-subtle` | white at 5%  | `slate-950` at 6%  | Dividers                                |
| `line`        | white at 10% | `slate-950` at 12% | Borders of cards, fields, and menus     |
| `line-strong` | white at 20% | `slate-950` at 25% | Hover of a border, outline of a tag dot |

### 3.3 Text

| Token              | Dark                  | Light                 | Use                                 |
| ------------------ | --------------------- | --------------------- | ----------------------------------- |
| `content-strong`   | `white` `#ffffff`     | `slate-950` `#020618` | Titles, values, active items        |
| `content`          | `slate-300` `#cad5e2` | `slate-700` `#314158` | Body text                           |
| `content-muted`    | `slate-400` `#90a1b9` | `slate-600` `#45556c` | Secondary text, icons, placeholders |
| `content-on-solid` | `white` `#ffffff`     | `white` `#ffffff`     | Text on a solid color               |

There are only three levels of text. If a text needs less attention than `content-muted`, remove it or make it smaller.

### 3.4 Accent

| Token                | Dark                 | Light                            | Use                                           |
| -------------------- | -------------------- | -------------------------------- | --------------------------------------------- |
| `accent`             | `pink-400` `#fb64b6` | `oklch(51% 0.215 3.9)` `#be0058` | Links, active icons, markers                  |
| `accent-solid`       | `pink-600` `#e60076` | `pink-600` `#e60076`             | Primary button, checked control, selected day |
| `accent-solid-hover` | `pink-700` `#c6005c` | `pink-700` `#c6005c`             | Hover of `accent-solid`                       |

`pink-600` is the brand color. It is the same in the two themes.

### 3.5 States

| Token                | Dark                  | Light                 | Use                                       |
| -------------------- | --------------------- | --------------------- | ----------------------------------------- |
| `danger`             | `red-300` `#ffa2a2`   | `red-800` `#9f0712`   | Error text, invalid border, urgent ticket |
| `danger-solid`       | `red-600` `#e7000b`   | `red-600` `#e7000b`   | Danger button                             |
| `danger-solid-hover` | `red-700` `#c10007`   | `red-700` `#c10007`   | Hover of `danger-solid`                   |
| `warning`            | `amber-300` `#ffd230` | `amber-800` `#973c00` | A risk, or an action that waits           |
| `success`            | `green-300` `#7bf1a8` | `green-800` `#016630` | A completed or valid state                |
| `info`               | `sky-300` `#74d4ff`   | `sky-800` `#00598a`   | A neutral fact, a ticket in progress      |
| `focus`              | `blue-400` `#51a2ff`  | `blue-600` `#155dfc`  | Focus indicator only                      |
| `selection`          | `blue-600` `#155dfc`  | `blue-600` `#155dfc`  | Highlighted item of a menu                |

### 3.6 Categories

Categories come from another tool, for example the status colors of Notion. They have no meaning in todai.

| Token        | Dark                              | Light                          |
| ------------ | --------------------------------- | ------------------------------ |
| `hue-gray`   | `zinc-300` `#d4d4d8`              | `zinc-600` `#52525c`           |
| `hue-brown`  | `oklch(75.6% 0.077 59)` `#d5a47f` | `oklch(48% 0.08 55)` `#80512f` |
| `hue-orange` | `orange-300` `#ffb86a`            | `orange-800` `#9f2d00`         |
| `hue-yellow` | `yellow-300` `#ffdf20`            | `yellow-800` `#894b00`         |
| `hue-green`  | `green-300` `#7bf1a8`             | `green-800` `#016630`          |
| `hue-blue`   | `sky-300` `#74d4ff`               | `sky-800` `#00598a`            |
| `hue-purple` | `purple-300` `#dab2ff`            | `purple-700` `#8200db`         |
| `hue-pink`   | `pink-300` `#fda5d5`              | `pink-800` `#a3004c`           |
| `hue-red`    | `red-300` `#ffa2a2`               | `red-800` `#9f0712`            |

The six colors below are for the persons of a team. Use them with `hue-blue`, `hue-orange`, `hue-green`, and `hue-purple`. These ten colors are easy to tell apart, also from `accent`.

| Token        | Dark                            | Light                           |
| ------------ | ------------------------------- | ------------------------------- |
| `hue-rose`   | `oklch(72% 0.068 18)` `#cc9495` | `oklch(34% 0.14 12)` `#6e0024`  |
| `hue-ochre`  | `oklch(72% 0.14 90)` `#c7a01e`  | `oklch(46% 0.09 84)` `#70530b`  |
| `hue-lime`   | `oklch(92% 0.19 108)` `#f2ed2b` | `oklch(34% 0.07 96)` `#433700`  |
| `hue-teal`   | `oklch(72% 0.09 210)` `#58b4c4` | `oklch(34% 0.06 222)` `#053f4e` |
| `hue-indigo` | `oklch(72% 0.14 270)` `#839ffc` | `oklch(42% 0.29 264)` `#0002e7` |
| `hue-orchid` | `oklch(92% 0.06 330)` `#fcd7f8` | `oklch(42% 0.15 324)` `#72277a` |

### 3.7 Tag and chantier colors

The user selects the color of a tag or a chantier. It is the same in the two themes, and we do not correct it.

- Show the color as a dot, or as a tinted background of 12% to 22%.
- Do not use the color for text. For example, the yellow preset has a contrast of only 1.60:1 on the light page.
- Always write the name of the tag or the chantier, or give it to a screen reader.
- Put a `line-strong` outline around the dot. Without it, a charcoal dot is almost invisible on the dark page (1.69:1).

The bar and the donut of a chantier use its color in three strengths:

| Tickets     | Style                                              |
| ----------- | -------------------------------------------------- |
| Completed   | The color at 100%                                  |
| Almost done | The color at 55%                                   |
| In progress | Stripes of the color, at 60% and 18%               |
| Cancelled   | Dots of `content-muted` that fade, after the total |

- Always describe the progress in words near the bar or the donut.
- The size of each part comes from the weight of its tickets.
- Cancelled tickets are not in the total. Do not use a color of status for them.
- A sprint has no color. Its bar uses `accent` in the same three strengths.

## 4. Emphasis

Use the lowest level that is sufficient. From the lowest to the highest:

| Level | Method                                                 | Example            |
| ----- | ------------------------------------------------------ | ------------------ |
| 1     | `content-muted`                                        | Date of a note     |
| 2     | `content`                                              | Text of a ticket   |
| 3     | `content-strong` with `font-medium` or `font-semibold` | Title of a card    |
| 4     | Tinted badge                                           | Urgent ticket      |
| 5     | `accent`                                               | Current page, link |
| 6     | `accent-solid`                                         | Main action        |

Rules for the accent:

- Use a maximum of one `accent-solid` button in a view or a modal.
- Use pink for an action, a link, a selected item, or a marker. Do not use it as decoration.
- Do not use pink for an error or a warning.
- Use blue only for the focus and the highlighted menu item. Pink and blue thus never have the same meaning.
- Underline the links that are inside a text. The color alone is not sufficient.

Rules for the tints:

- A tinted element uses one color three times: text at 100%, background at 8%, border at 30%.
- Example: `bg-danger/8 text-danger ring-danger/30`.
- Do not use a background of more than 8%. On a card, the contrast becomes insufficient for some colors.
- Do not put an `accent` tint on a card of a modal or of the side panel (4.39:1). Use another tone there.

## 5. Contrast

These minimums apply in the two themes. They come from [WCAG 2.2](https://www.w3.org/TR/WCAG22/), level AA:
criterion 1.4.3 for text, and criterion 1.4.11 for focus indicators and icons. The comment at the start of `theme.css` gives the formula.

| Element                                                        | Minimum    |
| -------------------------------------------------------------- | ---------- |
| Text, also placeholders and secondary text                     | 4.5:1      |
| Focus indicator, icon of a control, border that shows an error | 3:1        |
| Disabled control, pure decoration                              | No minimum |
| Cards that are dimmed while the user highlights another item   | No minimum |

If a color decision and a contrast rule disagree, the contrast rule wins.

Measured ratios of the main pairs:

| Pair                                      | Dark  | Light |
| ----------------------------------------- | ----- | ----- |
| `content` on `surface-page`               | 12.02 | 9.88  |
| `content-muted` on `surface-page`         | 6.79  | 7.23  |
| `content-muted` on `surface-raised`       | 5.58  | 7.56  |
| `accent` on `surface-page`                | 6.47  | 6.01  |
| `accent` on `surface-raised`              | 5.31  | 6.30  |
| `accent` on its tint, on `surface-raised` | 4.78  | 5.45  |
| `danger` on `surface-page`                | 9.29  | 8.00  |
| `content-on-solid` on `accent-solid`      | 4.54  | 4.54  |
| `content-on-solid` on `danger-solid`      | 4.76  | 4.76  |
| `content-on-solid` on `selection`         | 5.26  | 5.26  |
| `focus` on `surface-raised`               | 5.56  | 5.26  |

Pairs that are not permitted for text:

- `content-muted` on `fill-strong` in a raised surface (4.09:1 in the dark theme).
- `accent` on `fill-strong` (3.90:1 in the dark theme, on a raised surface).
- `accent` on its own tint, on `fill-strong`.

In these cases, use `content` or `content-strong` for the text. The icon can stay in `accent`.

## 6. Typography

### 6.1 Fonts

The interface uses Inter, as Linear does. Notion uses its own version of Inter.
The application contains the font files. It uses Google Fonts only if the local file does not load, and then the system font.
The license of Inter is SIL OFL 1.1. It permits commercial use.

| Utility               | Font                                                                       | Use                               |
| --------------------- | -------------------------------------------------------------------------- | --------------------------------- |
| `font-sans` (default) | `Inter, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif` | All the interface                 |
| `font-mono`           | `ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace`         | Code, Markdown source, file paths |

Do not use a serif font.

### 6.2 Sizes

| Utility        | Size / line height | Usual weight | Use                                                  |
| -------------- | ------------------ | ------------ | ---------------------------------------------------- |
| `text-caption` | 11 / 16 px         | semibold     | Counters, headings of tables and sections            |
| `text-small`   | 12 / 16 px         | regular      | Secondary text, badges, tooltips                     |
| `text-body`    | 14 / 20 px         | regular      | Paragraphs, messages, descriptions                   |
| `text-control` | 14 / 24 px         | medium       | Buttons, fields, rows with one line, titles of cards |
| `text-title`   | 18 / 28 px         | semibold     | Titles of modals and sections                        |
| `text-heading` | 20 / 28 px         | semibold     | Title of a page or an empty screen                   |

Do not use another size or another weight, and do not change the line height of a size. **(review)**

### 6.3 Weights and variants

| Variant                           | Use                                                                                                        |
| --------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Regular (400)                     | Default text                                                                                               |
| `font-medium` (500)               | Labels, names, links, active items                                                                         |
| `font-semibold` (600)             | Titles, buttons, badges, bold text in Markdown                                                             |
| `italic`                          | Only in the Markdown content of the user, or for an empty value. **(review)**                              |
| `uppercase` with `tracking-wider` | Only with `text-caption`, for headings of tables and sections. The initial of a workspace is an exception. |
| `underline`                       | Only for links                                                                                             |
| `line-through`                    | Only for completed or deleted text                                                                         |
| `tabular-nums`                    | Dates, durations, counters, and columns of numbers                                                         |

### 6.4 Text rules

- Use sentence case for titles, buttons, and labels: "Add a tag", not "Add A Tag".
- Align text to the left. Center it only in an empty screen, a loading screen, or a calendar.
- Limit a paragraph to approximately 70 characters in each line.
- If a name is too long for one line, truncate it and give the full name in a tooltip.

## 7. Spacing and sizes

The base unit is 4 px. Use the Tailwind scale: `1` is 4 px, `2` is 8 px, and `4` is 16 px.

| Value      | Use                                                   |
| ---------- | ----------------------------------------------------- |
| 4 px, 6 px | Between an icon and its text, inside a badge          |
| 8 px       | Between controls, inside a row                        |
| 12 px      | Inside a small card, between fields of the same group |
| 16 px      | Inside a card or a page, between groups               |
| 24 px      | Inside a modal, between sections                      |

Heights of the controls:

| Size           | Height | Use                                            |
| -------------- | ------ | ---------------------------------------------- |
| `xs`           | 24 px  | Action in a row                                |
| `sm`           | 28 px  | Toolbar, card                                  |
| `md` (default) | 36 px  | Form, modal                                    |
| `lg`           | 44 px  | Main action of an empty screen or a large form |

A target has a minimum size of 24 by 24 px. A smaller target needs the spacing that WCAG 2.5.8 accepts.

## 8. Shapes

Corners are always round. The radius becomes larger with the element.

| Utility        | Radius | Use                                                                                           |
| -------------- | ------ | --------------------------------------------------------------------------------------------- |
| `rounded-sm`   | 4 px   | Square checkboxes, keyboard hints, code, inline links                                         |
| `rounded-md`   | 6 px   | Controls `xs` and `sm`, badges, tooltips                                                      |
| `rounded-lg`   | 8 px   | Controls `md` and `lg`, fields, rows                                                          |
| `rounded-xl`   | 12 px  | Cards, menus, popovers, toasts, messages                                                      |
| `rounded-2xl`  | 16 px  | Modals                                                                                        |
| `rounded-full` | Circle | Dots, avatars, radio buttons, round icons, bars of progress, the mark that completes a ticket |

- An element inside another element has a smaller or equal radius.
- A round mark completes a ticket. A square checkbox selects a ticket or an option. Do not exchange the two shapes.
- Do not use square corners, except for a surface that touches the edge of the window.
- Do not use `rounded-full` for a button with text. That shape is not a part of the identity.

## 9. Borders and depth

A border separates surfaces before a shadow does.

| Level   | Background       | Border       | Shadow           | Use                               |
| ------- | ---------------- | ------------ | ---------------- | --------------------------------- |
| Flat    | `fill-subtle`    | `line`, 1 px | None             | Cards                             |
| Overlay | `surface-raised` | `line`, 1 px | `shadow-overlay` | Menus, popovers, tooltips, toasts |
| Modal   | `surface-raised` | `line`, 1 px | `shadow-modal`   | Modals, on `backdrop`             |

| Token            | Dark                               | Light                                    |
| ---------------- | ---------------------------------- | ---------------------------------------- |
| `shadow-overlay` | black at 30%, 0 10 px 15 px -3 px  | `slate-950` at 12%, 0 10 px 15 px -3 px  |
| `shadow-modal`   | black at 45%, 0 25 px 50 px -12 px | `slate-950` at 25%, 0 25 px 50 px -12 px |

- All borders have a width of 1 px. The focus indicator has a width of 2 px.
- Do not put a card inside a card. Use a divider with `line-subtle`.
- Do not use a gradient, except for the avatar of a workspace and the illustration of an empty screen. **(review)**
  The stripes of the tickets in progress are a pattern, and they stay.
- Do not use a glow, except for the light on the pointed ticket in a bar or a donut.
- Menus, popovers, and toasts are opaque. The backdrop of a modal blurs the page behind it, by 4 px. The modal itself is opaque. Do not put a blur behind a text, because it makes the contrast unpredictable. **(review)**

## 10. Icons

- Use the current set in `src/lib/shared/ui/icons/`: outline style, grid of 24 px, line of 1.5 px.
- The size is 16 px in the controls `xs`, `sm`, and `md`, and 20 px in the control `lg`. **(review)**
- An icon has the color of its text, or `content-muted` if it is alone.
- A button with only an icon has a label for screen readers and a tooltip.
- Do not use an emoji as an icon of the interface.

## 11. Motion

| Token             | Value                               | Use **(review)**                       |
| ----------------- | ----------------------------------- | -------------------------------------- |
| `duration-fast`   | 150 ms                              | Colors, opacity, small states          |
| `duration-normal` | 200 ms                              | Open and close of a section or a modal |
| `duration-slow`   | 300 ms                              | Side panel, movement of a card         |
| `ease-emphasized` | `cubic-bezier(0.32, 0.72, 0, 1)`    | Large movements                        |
| `ease-spring`     | `cubic-bezier(0.34, 1.56, 0.64, 1)` | Entry of a modal or a banner           |

- Motion explains a change. It is not decoration.
- If the user prefers reduced motion, all changes are immediate.
- The change of the theme has no animation.

## 12. States of a control

| State                   | Style                                                                        |
| ----------------------- | ---------------------------------------------------------------------------- |
| Hover                   | One level higher: `fill` becomes `fill-strong`, `line` becomes `line-strong` |
| Active                  | The same as hover                                                            |
| Selected                | `fill-strong`, with text in `content-strong` and icon in `accent`            |
| Focus from the keyboard | Outline of 2 px in `focus`, at 2 px from the element                         |
| Disabled                | Opacity of 50%, no hover                                                     |
| Invalid                 | Border in `danger`, and a message                                            |
| Pending                 | Progress indicator, same width                                               |

## 13. Reset and base styles

- The reset is Preflight. Tailwind includes it, and it removes the default styles of the browser.
- Do not add another reset, for example `normalize.css`.
- The file `src/lib/shared/ui/base.css` adds the default styles of todai: font, colors, focus, selected text, and scroll bars.
- Do not repeat a rule of Preflight in `base.css`.

## 14. Checklist for a new screen

- [ ] Outside `shared/ui/`, the classes only give the placement. The components give the appearance.
- [ ] In `shared/ui/`, each color, text size, radius, and duration is a token.
- [ ] There is a maximum of one primary button in each view. **(review)**
- [ ] The screen is readable in the dark theme and in the light theme.
- [ ] Each state has a text or an icon in addition to its color.
- [ ] The keyboard alone is sufficient for each action, and the focus is always visible.
- [ ] Each drag has an alternative in a menu.
- [ ] Each icon button has a label.
- [ ] `pnpm lint`, `pnpm check`, `pnpm test`, `pnpm build`, and `pnpm test:a11y` succeed. See [AGENTS.md](AGENTS.md#checks).
- [ ] Each control and each text comes from the [catalog](src/lib/shared/ui/README.md). See [section 1.2](src/lib/shared/ui/README.md#12-forbidden-outside-sharedui).
