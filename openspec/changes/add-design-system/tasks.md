# Tasks

Sections 1 to 5, 12, and 13 are one pull request each. In sections 6 to 11, each task is one pull request.
Do the sections in order. If a section says "parallel", its pull requests can go in any order.

For each pull request:

- `pnpm check`, `pnpm test`, and `pnpm lint` succeed.
- The migrated components are readable in the two themes on the preview page.
- The description contains an image before and after each visible change.

## 0. Before the start

- [x] 0.1 Get the approval of this change.

## 1. Correct the readability defects

- [ ] 1.1 Start the application with a light operating system. Confirm the defect A1 and keep an image.
- [x] 1.2 Set `"theme": "Dark"` on the window in `src-tauri/tauri.conf.json`.
- [x] 1.3 Set `color-scheme: dark` on `:root` in `src/app.css`.
- [x] 1.4 Replace `text-red-700` with `text-red-300` in `TicketCreateSection`, `TicketPanel`, and `TicketBoard`.
- [ ] 1.5 Examine all screens with a light operating system.

## 2. Add the tokens

- [x] 2.1 Create `src/lib/shared/ui/theme.css` with the tokens of `STYLE_GUIDE.md`, for the two themes. Add a comment with the use of each token, and the WCAG 2.2 comment of D14.
- [x] 2.2 Add the utilities `focus-ring`, `focus-ring-inset`, `surface-overlay`, and `link-text`.
- [x] 2.3 Import `theme.css` in `src/app.css`. Use `surface-page` for the page background.
- [x] 2.4 Create `src/lib/shared/ui/base.css` with the rules and the Preflight comment of D16. Do not add a reset. Import it in `src/app.css`. Move `color-scheme` to `theme.css`, for each theme (D9).
- [x] 2.5 Move `style-guide.md` to `STYLE_GUIDE.md` at the root, and `components.md` to `src/lib/shared/ui/README.md`. Add a link in `README.md` and `ARCHITECTURE.md`.
- [x] 2.6 Add the files of Inter 4.1 and `LICENSE.txt` in `src/lib/shared/ui/fonts/`. Add the two `@font-face` rules of D15 to `base.css`.
- [x] 2.7 Make sure that the application sends no request to Google when the local files are present.
- [ ] 2.8 Migrate `SettingsContainer.svelte` as the first example.

## 3. Add the test

- [x] 3.1 Create `src/lib/designSystem.test.ts` with the six rules of D12.
- [x] 3.2 Test each rule with one correct example and one incorrect example.
- [x] 3.3 Add the list of the files that are not migrated. Fail if a file in the list no longer breaks a rule.
- [x] 3.4 Add the contrast check of the approved pairs of tokens, for the two themes. Put a link to the WCAG 2.2 formula in a comment.
- [x] 3.5 Fail if a color token has no light value.
- [x] 3.6 Add `pnpm lint` and `pnpm build` to the CI.
- [x] 3.7 Add the section "Design system" to `ARCHITECTURE.md`.

## 4. Add the preview page

- [x] 4.1 Create `src/routes/design-system/` with the tokens and the current shared components.
- [x] 4.2 Add a theme selector to the page. It sets `data-theme` on the root element.
- [x] 4.3 Load the content only in development. Show the "not found" page in production.
- [x] 4.4 Make sure that `pnpm build` does not include the content of the page.
- [x] 4.5 Add `pnpm test:a11y` with Playwright and `axe-core`, for the four combinations of themes. Add it to the CI.
- [ ] 4.6 Check the Tab key on links and buttons in the real application on macOS. Correct the behavior in `base.css` or `Pressable` if necessary.
- [ ] 4.7 Limit the check to the migrated components until the end of section 9.

## 5. Migrate `Button`

- [x] 5.1 Create the folders of the five levels. Add the rule of the levels to `architecture.test.ts`.
- [x] 5.2 Move `Button.svelte` to `atoms/`. Add the prop `variant` and the size `md`. Replace the props `style` and `color` in all the files in the same step, thus without aliases.
- [x] 5.3 Replace the 23 colors with the four variants. Remove the `dark:` and `sm:` variants.
- [x] 5.4 Add the props `icon`, `iconEnd`, `href`, and `pending`.
- [x] 5.5 Show the variants, sizes, and states on the preview page.
- [x] 5.6 Add the test that finds a component without a preview.
- [x] 5.7 Add the first keyboard test, for `Button`. Use it as the model for the other components.

## 6. Behaviors and atoms

In sections 6 to 9, create or migrate all the entries of `src/lib/shared/ui/README.md` with the status "Current", "Changed", or "New".
Move each current file to the folder of its level. Show each component on the preview page, with its keys. Add a keyboard test for each interactive component.
The tasks of a section are parallel.

- [x] 6.1 Behaviors (section 3 of the catalog)
- [x] 6.2 Text (4.1)
- [x] 6.3 `Pressable`, `IconButton`, and the controls without a label (4.2 and 4.3)
- [x] 6.4 State and progress (4.4)
- [x] 6.5 Image and surface (4.5)

## 7. Wrappers

- [x] 7.1 Page wrappers (7.1)
- [x] 7.2 Content wrappers (7.2)

## 8. Molecules

- [x] 8.1 Fields (5.1)
- [x] 8.2 Actions and information (5.2 and 5.3)
- [x] 8.3 Rows and menu parts (5.4)

## 9. Organisms

- [x] 9.1 Floating elements (6.1)
- [x] 9.2 Messages (6.2)
- [x] 9.3 Collections (6.3)
- [x] 9.4 Time, and `FieldDate` (6.4 and 6.5)
- [x] 9.5 Navigation, form, and text (6.6)
- [x] 9.6 Charts (6.7). Replace the literal colors of `DonutChart` and `progressItems.ts` with tokens.
- [x] 9.7 Start the rules 5 and 6 of D12 for the new files.

## 10. Migrate the modules

The tasks are parallel. For each file, use the components of section 8 of `src/lib/shared/ui/README.md`. In each pull request:

- Remove the `<style>` blocks and the appearance classes. Keep the placement classes in the markup.
- Replace the forbidden raw elements with the shared components.
- Replace the old props of `Button` with `variant`.
- Remove the files from the list in the test.
- Examine the migrated screens in the real application.

- [x] 10.1 `core/time`
- [x] 10.2 `core/markdown` and `core/integrations`, with the `hue-*` tokens for Notion
- [x] 10.3 `domains/tags`
- [x] 10.4 `domains/workspaces`
- [x] 10.5 `domains/notes` and `domains/agenda`
- [x] 10.6 `domains/integrations`
- [x] 10.7 `domains/tickets/ui`. In `TicketPanelFilters` and `TicketsEmptyState`, show the tag color as a dot and not as the color of the text.
- [x] 10.8 `domains/tickets/board`. Add a menu action that moves a card to each other column.
- [x] 10.9 `domains/tickets/links`, with the `hue-*` tokens for Notion and GitHub
- [ ] 10.10 `domains/tickets/sync`. Add actions that change the position of a status without a drag.
- [x] 10.11 `domains/tickets/bulkEdit`
- [x] 10.12 `domains/planning`
- [x] 10.13 `domains/recap`. Add actions that change the position of a person without a drag.
- [x] 10.14 `domains/team`
- [x] 10.15 `shell` and `routes`

## 11. Components for the future features

Create the entries with the status "Future", except `CommandPalette`: its own OpenSpec change defines it.
Add a keyboard test for each interactive component. The tasks are parallel, also with section 10.

- [x] 11.1 Behaviors, atoms, and wrappers: `resize`, `virtualize`, `Slider`, `Grid`, `Center`, `Reveal`, `Sticky`
- [x] 11.2 Fields: `FieldNumber`, `FieldTime`, `FieldDuration`, `FieldSlider`
- [x] 11.3 Fields with a floating element: `FieldDateRange`, `FieldCombobox`, `FieldTokens`
- [x] 11.4 Actions: `ToggleButton`, `SplitButton`
- [x] 11.5 Information: `Breadcrumbs`, `Pagination`, `Stat`, `TreeList`
- [x] 11.6 Large elements: `Drawer`, `Wizard`
- [x] 11.7 Time: `Timeline`, `TimelineBar`, `TimelineMarker`. The Gantt mode has no specification yet. If it has one at that time, read it first.

## 12. Close the migration

- [x] 12.1 Remove the props `style` and `color` of `Button`, and the size `regular`. Task 5.2 already did it.
- [x] 12.2 Remove the empty migration list from the test.
- [x] 12.3 Remove the default palette with `--color-*: initial` in `theme.css`. Make sure that `pnpm build` succeeds.
- [x] 12.4 Run the audit commands of `proposal.md` again. The commands for A2, A3, A5, and A15 give zero. The command for A17 gives zero appearance classes.
- [ ] 12.5 Add the keyboard tests of the complete paths of D17, with a simulated backend.
- [ ] 12.6 Examine the application with the keyboard only, with a screen reader, and with reduced motion.

## 13. Add the light theme

- [x] 13.1 Create `src/lib/shell/themeState.svelte.ts` with the three values, and its tests.
- [x] 13.2 Set `data-theme` before the first image, with a script in `src/app.html`.
- [x] 13.3 Add the permission `core:window:allow-set-theme`. Call `setTheme` for the title bar.
- [x] 13.4 Add the page `/settings/appearance` with `FieldRadio`, and its link in the side panel.
- [x] 13.5 Remove `"theme": "Dark"` from `src-tauri/tauri.conf.json`.
- [ ] 13.6 Examine all screens in the two themes, with a light and a dark operating system.
- [ ] 13.7 After the release, merge the delta specification into `openspec/specs/design-system/`. Move this folder to `openspec/changes/archive/`.
