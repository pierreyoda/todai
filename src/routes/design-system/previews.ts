import type { Component } from "svelte";

/** A key of an interactive component, and what it does: the tests press them. */
export type PreviewKey = { keys: string; action: string };

/** What a file `previews/<level>/<Name>.preview.svelte` exports. */
export type Preview = { default: Component; keys?: readonly PreviewKey[] };

/**
 * How to load the preview of each component, by its path in `shared/ui` (e.g. `atoms/Button`). None of them is in the
 * production build, which drops this condition.
 */
export const previews: Record<string, () => Promise<Preview>> = import.meta.env
  .DEV
  ? Object.fromEntries(
      Object.entries(
        import.meta.glob<Preview>("./previews/**/*.preview.svelte"),
      ).map(([path, load]) => [
        path.replace(/^\.\/previews\/|\.preview\.svelte$/g, ""),
        load,
      ]),
    )
  : {};
