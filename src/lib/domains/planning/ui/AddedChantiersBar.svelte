<script lang="ts">
import type { Snippet } from "svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import type { Selection } from "#shared/utils/selection.svelte.ts";
import type { Chantier } from "../model/types";
import type { AddedActions } from "../state/addedActions.svelte";

/** Above the chantiers that the synced sprints added: selects them all, and acts on the selected ones. */
type AddedChantiersBarProps = {
  /** Those shown. */
  chantiers: readonly Chantier[];
  selection: Selection<Chantier["id"]>;
  actions: AddedActions;
  /** While none is selected: what's shown wouldn't change under the selection. */
  filter: Snippet;
};
const { chantiers, selection, actions, filter }: AddedChantiersBarProps =
  $props();

const selected = $derived(chantiers.filter(({ id }) => selection.has(id)));
const isPending = $derived(selected.some(actions.isPending));
const act = async (action: AddedActions["keep"]) => {
  // Else they can be tried again
  if (await action(selected)) selection.clear();
};
</script>

<div class={["bar", selected.length > 0 && "selecting"]}>
  <label class="all">
    <input
      type="checkbox"
      checked={selection.isAll}
      indeterminate={selected.length > 0 && !selection.isAll}
      onchange={() => selection.toggleAll()}
    />
    {#if selected.length > 0}
      <span class="count">{selected.length} of {chantiers.length} selected</span>
    {:else}
      Select all
    {/if}
  </label>
  {#if selected.length > 0}
    <div class="actions" role="group" aria-label="With the selected chantiers">
      <Button
        variant="ghost"
        size="sm"
        disabled={isPending}
        onclick={() => act(actions.keep)}
      >
        <IconPlus class="self-center" />
        Move to my chantiers
      </Button>
      <Button
        variant="ghost"
        size="sm"
        disabled={isPending}
        onclick={() => act(actions.dismiss)}
      >
        <IconXMark class="self-center" />
        Dismiss
      </Button>
      <Button
        variant="ghost"
        size="sm"
        class="text-slate-300!"
        onclick={() => selection.clear()}
      >
        Clear
      </Button>
    </div>
  {:else}
    {@render filter()}
  {/if}
</div>

<style lang="postcss">
  @reference "tailwindcss";

  /* As high in both states, for the items not to move. Its checkbox is above theirs. */
  .bar {
    @apply mb-2 flex min-h-11 items-center gap-4 rounded-lg border border-transparent pr-2 pl-4;

    /* Stays in reach along a long list: at the very top, over the padding of the page, for no item to show above it */
    &.selecting {
      @apply sticky -top-6 z-10 border-slate-500 bg-slate-700 shadow-lg;
    }
  }

  .all {
    @apply flex shrink-0 cursor-pointer items-center gap-3.5 text-sm/6 text-slate-300 select-none;

    input {
      @apply size-4 shrink-0 cursor-pointer accent-pink-500;
    }
  }

  .count {
    @apply font-medium text-white tabular-nums;
  }

  .actions {
    @apply ml-auto flex min-w-0 items-center gap-1;
  }
</style>
