# Guide for contributors and agents

This repository is public. Do not add company data, personal data, or secrets.

## Checks

Run these checks before you mark a pull request as ready. They match [the CI workflow](.github/workflows/tests.yml).

- `pnpm lint`: Biome. Checks the format and the lint. A warning fails the check.
- `pnpm check`: types of the Svelte and TypeScript files.
- `pnpm test`: unit tests, with the architecture and design system tests.
- `pnpm build`: production build.
- `pnpm test:a11y`: browser tests. Run `pnpm exec playwright install webkit` once before them. The CI runs only the tests that the changed files concern, as `pnpm test:a11y:changed` does. [Their guide](tests/a11y/README.md) tells how to write one.
- `pnpm check:migrations`: each new migration sorts after those of `main`.
- `pnpm fmt:rust:check`: format of the backend.
- `pnpm lint:rust`: Clippy. A warning fails the check. The command first updates Rust to the latest stable version, as the CI uses it. It needs a network connection.
- `cd src-tauri && cargo test --locked`: backend tests.

The setup and the development commands are in [`README.md`](README.md).

### Code for one platform

The CI runs Clippy only on Ubuntu. It does not examine the code that compiles only on macOS or on Windows.

If you change such code, run `pnpm lint:rust` on that platform before you mark the pull request as ready. Correct each error and each warning. In the pull request, name the platform that you examined. If you cannot use that platform, write this in the pull request.

## Lint exceptions

Do not add a `biome-ignore` comment or an `expect` attribute if you can change the code to obey the rule.

An exception is acceptable only if the code cannot obey the rule and keep its behavior. Then obey these rules:

- Put the comment on the smallest possible scope.
- Name the exact rule.
- After the colon, write why this code needs the exception. Biome rejects a comment without a reason.

For `noAwaitInLoops`, use `Promise.all` if the calls are independent. A sequence is acceptable if a call depends on the previous call.

In Rust, use `#[expect(lint, reason = "...")]`, not `#[allow]`. Clippy rejects `allow`, and an `expect` without a reason. The lints are in [`Cargo.toml`](src-tauri/Cargo.toml).

## Interface work

1. Start in the component catalog, [`src/lib/shared/ui/README.md`](src/lib/shared/ui/README.md). Use an existing component before you create one.
2. Outside `src/lib/shared/ui/`, a class only places an element. Section 1.1 of the catalog lists the placement classes.
3. Outside `src/lib/shared/ui/`, do not add a `<style>` block. Do not use a raw control. Section 1.2 of the catalog gives the component to use.
4. Use a token, never a palette color. The tokens are in [`theme.css`](src/lib/shared/ui/theme.css). Their rules are in [`STYLE_GUIDE.md`](STYLE_GUIDE.md).
5. Each screen works in the dark theme and in the light theme. The keyboard alone reaches each action. Section 2.4 of the catalog gives the keys.

The file [`src/lib/designSystem.test.ts`](src/lib/designSystem.test.ts) enforces items 2 to 4. Its rules are in [`tests/design-system/rules.ts`](tests/design-system/rules.ts).

## Architecture

The layers and the import rules are in [`ARCHITECTURE.md`](ARCHITECTURE.md). [`src/lib/architecture.test.ts`](src/lib/architecture.test.ts) enforces them.

## Specifications and pull requests

A change of behavior needs an approved specification first. Read [`openspec/WORKFLOW.md`](openspec/WORKFLOW.md) before you open a pull request. It gives the states of a specification, and the rules for drafts, assignees, and reviewers.

## Database migrations

The workspace migrations are in `src-tauri/migrations/`. The application migrations are in `src-tauri/migrations-app/`.

- Do not change a committed migration.
- Make one folder for each migration, with the name `YYYY-MM-DD_NN-name`. `NN` is the order of the migration in that day, from `01`.
- In the folder, add `up.sql` and `down.sql`. The `down.sql` restores the schema as it was before the `up.sql`.
- Add the folder to the list in [`database.rs`](src-tauri/src/database.rs). The tests examine the names, the order and each `down`.
- Give a new migration a name that sorts after all the migrations of `main`. If `main` gets a later one first, change the date of yours. The CI examines this.

A `down` does not restore removed data. To recover data, restore a backup.

## Keep the documents correct

This rule applies to people and to AI agents. It applies to every pull request.

A change updates, in the same pull request, each document that the change makes incorrect.
The reviewer refuses a pull request that leaves a document incorrect.

| If you change                                   | Update                                                                                                         |
| ----------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| A shared component: its props, states, or keys  | Its row in [the catalog](src/lib/shared/ui/README.md), and its preview in `src/routes/design-system/previews/` |
| A rule of placement or of the components        | [The catalog](src/lib/shared/ui/README.md), sections 1 and 2                                                   |
| A token in `theme.css`                          | The same token in [`STYLE_GUIDE.md`](STYLE_GUIDE.md), in the same table                                        |
| A visual rule                                   | [`STYLE_GUIDE.md`](STYLE_GUIDE.md)                                                                             |
| A layer, a domain, or an import between domains | [`ARCHITECTURE.md`](ARCHITECTURE.md), and `DOMAINS` in `src/lib/architecture.test.ts`                          |
| A command, a setup step, or a check             | [`README.md`](README.md), and the section "Checks" of this file                                                |
| The behavior of the application                 | Its specification in `openspec/changes/<change>/`                                                              |
| The process of specifications or pull requests  | [`openspec/WORKFLOW.md`](openspec/WORKFLOW.md)                                                                 |

Each rule lives in one document. Link to it. Do not copy it.
Some tests check parts of this table. The reviewer checks the rest.

New text in Markdown follows ASD-STE100. See [`openspec/README.md`](openspec/README.md), section "Writing rules".
