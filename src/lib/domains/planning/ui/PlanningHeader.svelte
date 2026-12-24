<script lang="ts">
import type { Snippet } from "svelte";

/** At the top of the page of a sprint, or of a chantier: what it is, above its tickets. */
type PlanningHeaderProps = {
  /** On the left of all but its children, e.g. a chart of its progress. */
  aside?: Snippet;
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
const { aside, title, badge, actions, details, children }: PlanningHeaderProps =
  $props();
</script>

<header class="header">
  <div class={["top", aside && "with-aside"]}>
    {@render aside?.()}
    <div class="main">
      <div class="line">
        <h1 class="title">{title}</h1>
        {@render badge?.()}
        <div class="actions">{@render actions()}</div>
      </div>
      <div class="details">{@render details()}</div>
    </div>
  </div>
  {@render children?.()}
</header>

<style lang="postcss">
  @reference "tailwindcss";

  .header {
    @apply @container flex shrink-0 flex-col gap-2 border-b border-white/5 px-6 pt-5 pb-4;
  }

  .top {
    @apply flex items-center gap-6;
  }

  .main {
    @apply flex min-w-0 flex-1 flex-col gap-2;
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

  /* Smaller in a narrow window, with the buttons under the title: it would be cut otherwise */
  .with-aside {
    @apply @max-[40rem]:items-start @max-[40rem]:gap-5 @max-[40rem]:[--chart-size:--spacing(18)];

    .line {
      @apply @max-[40rem]:flex-wrap @max-[40rem]:gap-y-2;
    }

    .title {
      @apply @max-[40rem]:basis-full;
    }

    .actions {
      @apply @max-[40rem]:ml-0;
    }
  }
</style>
