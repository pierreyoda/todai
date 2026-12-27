import type { Component } from "svelte";
import { partsOf } from "./browse";

/** A key of an interactive component, and what it does. The tests of `tests/a11y/` press keys, but do not read this list. */
export type PreviewKey = { keys: string; action: string };

/** What a file `previews/<level>/<Name>.preview.svelte` exports. */
export type Preview = { default: Component; keys?: readonly PreviewKey[] };

const nameOf = (path: string): string =>
  path.replace(/^\.\/previews\/|\.preview\.svelte$/g, "");

/**
 * How to load the preview of each component, by its path in `shared/ui` (e.g. `atoms/Button`). None of them is in the
 * production build, which drops this condition.
 */
export const previews: Record<string, () => Promise<Preview>> = import.meta.env
  .DEV
  ? Object.fromEntries(
      Object.entries(
        import.meta.glob<Preview>("./previews/**/*.preview.svelte"),
      ).map(([path, load]) => [nameOf(path), load]),
    )
  : {};

/** The components without a preview of their own that each preview shows. */
export const loadParts = async (): Promise<Map<string, string[]>> => {
  if (!import.meta.env.DEV) return new Map();
  const sources = import.meta.glob<string>("./previews/**/*.preview.svelte", {
    query: "?raw",
    import: "default",
  });
  const names = Object.keys(previews);
  return new Map(
    await Promise.all(
      Object.entries(sources).map(
        async ([path, load]) =>
          [nameOf(path), partsOf(await load(), names)] as const,
      ),
    ),
  );
};
