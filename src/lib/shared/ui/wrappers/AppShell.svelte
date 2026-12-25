<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";

/** The frame of the application: the side panel, and the page next to it, which takes the width left. */
type AppShellProps = Omit<HTMLAttributes<HTMLDivElement>, "class" | "style"> & {
  /** The page: a `Page`, or what shows its loading. */
  children: Snippet;
  /** A `Sidebar`. Without one, e.g. before there is anything to navigate to, the page takes the whole width. */
  sidebar?: Snippet;
  /** Above both, e.g. what the user must know on any page. */
  banner?: Snippet;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  sidebar,
  banner,
  class: extraClass,
  ...rest
}: AppShellProps = $props();
</script>

<div {...rest} class={["app-shell", extraClass]}>
  {#if banner}
    <div class="banner">{@render banner()}</div>
  {/if}
  <div class="body">
    {@render sidebar?.()}
    <main class="main">{@render children()}</main>
  </div>
</div>

<style lang="postcss">
  @reference "../theme.css";

  .app-shell {
    @apply flex h-full w-full min-w-0 flex-col bg-surface-page;
  }

  .banner {
    @apply shrink-0;
  }

  .body {
    @apply flex min-h-0 flex-1;
  }

  /* A row, as wide as the side panel allows rather than as its content */
  .main {
    @apply flex h-full min-w-0 flex-1;
  }
</style>
