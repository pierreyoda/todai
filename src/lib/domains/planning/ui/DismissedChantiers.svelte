<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import Dot from "#shared/ui/atoms/Dot.svelte";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import List from "#shared/ui/organisms/List.svelte";
import { resolve } from "$app/paths";
import type { Chantier } from "../model/types";
import type { AddedActions } from "../state/addedActions.svelte";

/** The chantiers that the user dismissed, once asked for: they can be brought back. */
type DismissedChantiersProps = {
  /** Shows nothing without any. */
  chantiers: readonly Chantier[];
  actions: AddedActions;
};
const { chantiers, actions: added }: DismissedChantiersProps = $props();

let open = $state(false);
</script>

{#if chantiers.length > 0}
  <Collapse
    bind:open
    size="small"
    heading={`${open ? "Hide" : "Show"} ${chantiers.length} dismissed`}
    class="mt-2"
  >
    {#snippet actions()}
      {#if open && chantiers.length > 1}
        <Button
          variant="ghost"
          size="xs"
          class="mr-3"
          disabled={chantiers.some(added.isPending)}
          onclick={() => void added.restore(chantiers)}
        >
          Restore all
        </Button>
      {/if}
    {/snippet}
    <List items={chantiers} label="Dismissed chantiers" class="mt-1">
      {#snippet item(chantier)}
        <ListItem
          size="sm"
          href={resolve("/(workspace)/chantiers/[id]", { id: chantier.id })}
          title={chantier.name}
          showActions
        >
          {#snippet leading()}
            <Dot color={chantier.color} />
          {/snippet}
          {#snippet actions()}
            <Button
              variant="ghost"
              size="xs"
              class="mr-1"
              aria-label="Restore: {chantier.name}"
              disabled={added.isPending(chantier)}
              onclick={() => void added.restore([chantier])}
            >
              Restore
            </Button>
          {/snippet}
        </ListItem>
      {/snippet}
    </List>
  </Collapse>
{/if}
