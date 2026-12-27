# todai

## Frontend architecture

The frontend (`src/`) is organized by domain. `src/lib/architecture.test.ts` checks these rules at each `pnpm test`.

- `src/lib/shared/`: what knows nothing of todai's domains. `ui/` (UI kit, icons), `utils/` (toasts, autosave,
  timestamps…), `ipc/` (`createInvoker`, `queryClient`, `workspaceDataKey`, `MutationHooks`).
- `src/lib/core/<module>/`: building blocks, e.g. `time` (`Day`, `Month`, `Week`, the date picker), `markdown`, and `integrations`.
- `src/lib/domains/<domain>/`: `agenda`, `charts`, `integrations`, `notes`, `people`, `planning`, `recap`, `tags`, `team`,
  `tickets` (with `board/`, `bulkEdit/`, `links/`, `sync/`), and `workspaces` (with `backups/`).
- `src/lib/shell/`: the app's frame, e.g. `SidePanel`, `ActiveWorkspaceGuard`.
- `src/routes/`: thin pages composing the above. The pages of the `(workspace)` group only show once the active
  workspace is usable.

### Layers

A layer never imports a higher one: `shared`, then `core` (importing only `shared`), then the domains, then `shell`, then
`routes`. A domain only imports the domains that `DOMAINS` in the architecture test lists for it.

### Imports

- Across modules, through the aliases of `package.json`: `#shared/<file, with its extension>`, `#core/<module>`,
  `#domains/<domain>`, `#shell/<file, with its extension>`. `#core/…` and `#domains/…` only reach the module's
  `index.ts`, its public surface: export something there to use it elsewhere.
- Within a module: relatively, leaving out `.ts`.

### Within a domain

- `model/`: types and pure rules, with their tests. No Svelte, TanStack Query or Tauri.
- `api/`: `commands.ts` (its backend commands, behind an `invoke…` from `createInvoker`), `queries.ts` (query keys,
  under `workspaceDataKey` when the data comes from the active workspace's database, and query options),
  `mutations.ts`.
- `state/`: client state, in `*.svelte.ts`.
- `ui/`: components. They read through queries, but never call `createMutation`, `useQueryClient` or an `invoke…`.

### Mutations

Each mutation is a `createXxxMutation` factory in its domain's `api/mutations.ts` ("Add" for a creation). It owns the
backend call, the cache's refresh or update, toasts and undo. A component passes its own reactions (e.g. closing its
modal) as hooks, `{ onSuccess, onError }` (see `MutationHooks`): the factory calls them first, before returning the
cache's refresh. A `mutate(..., { onSuccess })` callback would only run once the cache is refetched, and not at all once
the component is gone.

### Editor

The aliases of `package.json` are mirrored in the `paths` of `tsconfig.json` (the architecture test checks it): change
both together. The Svelte language server doesn't reread `package.json`, only `tsconfig.json`, so without them it would
keep reporting the imports as missing (e.g. after switching branches) until restarted.

### Design system

- [`STYLE_GUIDE.md`](STYLE_GUIDE.md) gives the visual rules, and `src/lib/shared/ui/theme.css` their values as tokens.
- [The catalog](src/lib/shared/ui/README.md) lists the shared components, by level: `behaviors/`, `icons/` and `atoms/`,
  `wrappers/`, `molecules/`, then `organisms/`. A component only imports those of its level or of a lower one.
- Outside `shared/ui`, a class only places an element, and there is no `<style>` block: a new appearance is a prop or a
  component of `shared/ui`.
- Each shared component has a preview in `src/routes/design-system/previews`, shown by `/design-system` in development.
  A part that only another component uses has no preview of its own. The catalog lists it as a part.

`src/lib/designSystem.test.ts` checks these rules and the contrast of the colors: `node tests/design-system/check.ts
<part of a path>` tells how some files break them. `pnpm test:a11y` checks the previews in WebKit, with axe, in both themes.
The files in `tests/a11y/` also press the keys of most interactive components. Add such a file for a new one.
Run `pnpm exec playwright install webkit` once before it.
The tests have two suites: `design-system` and `app`. On a pull request, the CI runs only what the changed files concern:
`tests/a11y/selection` finds the components that import them. On `main`, it runs everything. `pnpm test:a11y:changed` does
the same as a pull request, for the changes since `origin/main`.
