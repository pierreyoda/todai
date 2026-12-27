# Browser tests

These tests use Playwright in WebKit, the engine of the application on macOS and Linux. They check the accessibility with axe, the keys, and the main actions.

## Run the tests

Run `pnpm exec playwright install webkit` once.

| Command                                          | What it runs                                 |
| ------------------------------------------------ | -------------------------------------------- |
| `pnpm test:a11y`                                 | All the tests                                |
| `pnpm test:a11y:changed`                         | The tests of the changes since `origin/main` |
| `pnpm test:a11y --project=design-system`         | The shared components                        |
| `pnpm test:a11y --project=app`                   | The application                              |
| `pnpm test:a11y tests/a11y/atoms/Button.a11y.ts` | One file                                     |
| `pnpm test:a11y -g "the palette opens"`          | The tests whose title contains this text     |

`pnpm test:a11y:changed` needs an up-to-date `origin/main`. Run `git fetch origin` before it.

## Configuration

- [`playwright.config.ts`](../../playwright.config.ts): the two suites, the workers, the port and the time limit.
- [`server.ts`](server.ts): the build that the tests open. Playwright builds the application once in development mode, then serves it. The output is in `.svelte-kit/a11y`.
- [`selection/selection.ts`](selection/selection.ts): the rules that select the tests from the changed files.
- [`progress.ts`](progress.ts): the log of the CI. It shows the duration of each test, then the 10 slowest tests.

The tests do not reload after a change of the code. Run the command again.

## In the CI

- On a pull request, the CI runs only the tests that the changed files concern. On `main`, it runs all of them.
- Playwright stops after 9 minutes, and the job stops after 10 minutes. If a suite reaches the limit, make the tests faster. Do not raise the limit.

## Add a test for a shared component

1. Add the preview of the component in `src/routes/design-system/previews`. [`previews.a11y.ts`](previews.a11y.ts) then checks it with axe in the two themes. No other step is necessary for this check.
2. If the component has keys, add `tests/a11y/<level>/<Name>.a11y.ts`.
3. Open the preview with `openPreview(page, "<level>/<Name>")` from [`preview.ts`](preview.ts).
4. Write the name of the preview as a complete text between double quotes. The selection reads it to find the test.
5. Use `tab` and `tabTo` to move the focus. In WebKit on macOS, the Tab key alone does not go to each control.

## Add a test for the application

1. Add the test in `tests/a11y/app`. [`screens.a11y.ts`](screens.a11y.ts) already checks each new page with axe.
2. Open the page with `openApp(page, path, options)` from [`app/openApp.ts`](app/openApp.ts). It uses a simulated backend and a fixed date.
3. Use the option `data` or `change` for special data. Use `pending` or `failing` for a slow command or an error.
4. If the page calls a new command, add the command to [`app/commands.ts`](app/commands.ts).

## Keep the tests fast

- A page load is the main cost of a test. If some checks need the same page and the same data, do them in one test.
- Use `violationsIn` from [`axe.ts`](axe.ts) for axe. It loads axe once per page.
- To check the two themes, call `setTheme` in the same test. Do not load the page again.
- If an element moves, call `page.emulateMedia({ reducedMotion: "reduce" })` before you open the page. Playwright waits until an element is still.
- Wait for a visible result with `expect`. Do not use `page.waitForTimeout`, unless the test is about a duration.

## Change the selection

A file without a rule runs all the tests. If you add a folder or an import alias, update `RULES` in `selection/selection.ts` or `ALIASES` in `selection/graph.ts`. [`src/lib/a11ySelection.test.ts`](../../src/lib/a11ySelection.test.ts) checks the rules.

The selection follows the imports. It does not see an effect without an import, for example a global selector.
