<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import type { Chantier } from "../model/types";
import type { AddedActions } from "../state/addedActions.svelte";

/** What can be done, from the list, of a chantier that a synced sprint added. */
type AddedChantierActionsProps = {
  chantier: Chantier;
  actions: AddedActions;
};
const { chantier, actions }: AddedChantierActionsProps = $props();

const buttons = $derived([
  { label: "Move to my chantiers", Icon: IconPlus, act: actions.keep },
  { label: "Dismiss", Icon: IconXMark, act: actions.dismiss },
]);
</script>

<div class="flex shrink-0 items-center gap-1">
  {#each buttons as { label, Icon, act } (label)}
    <Button
      variant="ghost"
      size="xs"
      class="shrink-0 text-slate-300!"
      title={label}
      aria-label="{label}: {chantier.name}"
      disabled={actions.isPending(chantier)}
      onclick={() => void act([chantier])}
    >
      <Icon class="self-center" />
      <!-- Only its icon in a narrow list, for the names to stay readable -->
      <span class="hidden @4xl:inline">{label}</span>
    </Button>
  {/each}
</div>
