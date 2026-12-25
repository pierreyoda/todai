<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import type { Chantier } from "../model/types";
import type { AddedActions } from "../state/addedActions.svelte";

/** What can be done, from the list, of a chantier that a synced sprint added. */
type AddedChantierActionsProps = {
  chantier: Chantier;
  actions: AddedActions;
};
const { chantier, actions }: AddedChantierActionsProps = $props();

const buttons = $derived([
  { label: "Move to my chantiers", icon: IconPlus, act: actions.keep },
  { label: "Dismiss", icon: IconXMark, act: actions.dismiss },
]);
</script>

<Inline gap="xs">
  {#each buttons as { label, icon, act } (label)}
    <Button
      variant="ghost"
      size="xs"
      {icon}
      title={label}
      aria-label="{label}: {chantier.name}"
      disabled={actions.isPending(chantier)}
      onclick={() => void act([chantier])}
    >
      <!-- Only its icon in a narrow list, for the names to stay readable -->
      <span class="hidden @4xl:block">{label}</span>
    </Button>
  {/each}
</Inline>
