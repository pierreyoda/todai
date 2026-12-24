<script lang="ts">
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import { nameSprints, type SprintName } from "../model/changes";

/** The sprints that a ticket is in. */
type SprintNamesProps = {
  sprints: readonly SprintName[];
  /** All those of the workspace: only what tells them apart is shown. */
  all: readonly SprintName[];
};
const { sprints, all }: SprintNamesProps = $props();

const names = $derived(nameSprints(sprints, all));
</script>

<span
  class={["sprints", !names && "none"]}
  title={sprints.map(({ name }) => name).join(" + ") || undefined}
>
  {#if names}
    <IconFlag class="size-3.5 shrink-0 text-slate-400" />
  {/if}
  <span class="names">{names ?? "None"}</span>
</span>

<style lang="postcss">
  @reference "tailwindcss";

  .sprints {
    @apply inline-flex min-w-0 items-center gap-1.5 text-slate-200 tabular-nums;

    &.none {
      @apply text-slate-400 italic;
    }
  }

  .names {
    @apply min-w-0 wrap-anywhere;
  }
</style>
