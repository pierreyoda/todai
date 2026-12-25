<script lang="ts">
import type { Snippet } from "svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Toolbar from "#shared/ui/wrappers/Toolbar.svelte";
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

<!--
  As high in both states, for the items not to move. Its checkbox is above theirs. With some selected, it stays in reach
  along a long list.
-->
<Toolbar
  label={selected.length > 0
    ? "With the selected chantiers"
    : "Which chantiers"}
  gap="lg"
  raised={selected.length > 0}
  class={["mb-2 min-h-11", selected.length > 0 && "sticky top-0 z-raised"]}
>
  {#snippet start()}
    <FieldCheckbox
      label={selected.length > 0
        ? `${selected.length} of ${chantiers.length} selected`
        : "Select all"}
      checked={selection.isAll}
      indeterminate={selected.length > 0 && !selection.isAll}
      onchange={() => selection.toggleAll()}
      class="ml-4"
    />
    {#if selected.length === 0}
      {@render filter()}
    {/if}
  {/snippet}
  {#snippet end()}
    {#if selected.length > 0}
      <Inline gap="xs" class="mr-2">
        <Button
          variant="ghost"
          size="sm"
          icon={IconPlus}
          disabled={isPending}
          onclick={() => act(actions.keep)}
        >
          Move to my chantiers
        </Button>
        <Button
          variant="ghost"
          size="sm"
          icon={IconXMark}
          disabled={isPending}
          onclick={() => act(actions.dismiss)}
        >
          Dismiss
        </Button>
        <Button variant="ghost" size="sm" onclick={() => selection.clear()}>
          Clear
        </Button>
      </Inline>
    {/if}
  {/snippet}
</Toolbar>
