<script lang="ts">
import { changeName, countOf, describeChange } from "../model/changes";
import type { PreviewedChange } from "../model/types";

/** Changes that have the same state, under a title: nothing without any. */
type PushedChangesProps = {
  title: string;
  changes: readonly PreviewedChange[];
};
const { title, changes }: PushedChangesProps = $props();

/** A first push can have thousands. */
const MAX_SHOWN = 100;
const titleId = $props.id();
</script>

{#if changes.length > 0}
  <section aria-labelledby={titleId}>
    <h3 id={titleId} class="title">
      {title}
      <span class="count">{changes.length.toLocaleString("en-US")}</span>
    </h3>
    <ul class="changes">
      {#each changes.slice(0, MAX_SHOWN) as change (change.path)}
        <li class="change">
          <span class="name">{changeName(change)}</span>
          <span class="description">{describeChange(change)}</span>
        </li>
      {/each}
      {#if changes.length > MAX_SHOWN}
        <li class="description">
          And {countOf(changes.length - MAX_SHOWN, "other")}
        </li>
      {/if}
    </ul>
  </section>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .title {
    @apply mb-1.5 text-sm/5 font-medium text-slate-300;
  }

  .count {
    @apply ml-1 text-slate-500 tabular-nums;
  }

  .changes {
    @apply flex max-h-48 flex-col gap-1.5 overflow-y-auto rounded-lg bg-white/3 px-3 py-2 ring-1 ring-white/10;
  }

  .change {
    @apply flex items-baseline justify-between gap-4;
  }

  .name {
    @apply min-w-0 truncate text-sm/5 text-white;
  }

  .description {
    @apply shrink-0 text-xs/5 text-slate-400;
  }
</style>
