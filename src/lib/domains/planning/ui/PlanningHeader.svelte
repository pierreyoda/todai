<script lang="ts">
import type { Snippet } from "svelte";

/** At the top of the page of a sprint, or of a chantier: what it is, above its tickets. */
type PlanningHeaderProps = {
  /** Before the title, e.g. its color. */
  leading?: Snippet;
  title: string;
  /** After the title, e.g. its state. */
  badge?: Snippet;
  /** On the right, e.g. a button to edit it. */
  actions: Snippet;
  /** Under the title, on a line. */
  details: Snippet;
  /** Under them, e.g. its description. */
  children?: Snippet;
};
const {
  leading,
  title,
  badge,
  actions,
  details,
  children,
}: PlanningHeaderProps = $props();
</script>

<header class="header">
  <div class="line">
    {@render leading?.()}
    <h1 class="title">{title}</h1>
    {@render badge?.()}
    <div class="actions">{@render actions()}</div>
  </div>
  <div class="details">{@render details()}</div>
  {@render children?.()}
</header>

<style lang="postcss">
  @reference "tailwindcss";

  .header {
    @apply flex shrink-0 flex-col gap-2 border-b border-white/5 px-6 pt-5 pb-4;
  }

  .line {
    @apply flex items-center gap-3;
  }

  .title {
    @apply min-w-0 truncate text-xl font-semibold text-white;
  }

  .actions {
    @apply ml-auto flex shrink-0 items-center gap-2;
  }

  .details {
    @apply flex flex-wrap items-center gap-x-6 gap-y-1 text-sm text-slate-300;
  }
</style>
