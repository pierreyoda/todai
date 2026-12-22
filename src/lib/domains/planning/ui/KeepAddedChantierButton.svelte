<script lang="ts">
import Button from "#shared/ui/Button.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { createKeepAddedChantierMutation } from "../api/mutations";
import type { Chantier } from "../model/types";

/** Moves a chantier that a synced sprint added to those of the user, from the list. */
type KeepAddedChantierButtonProps = {
  chantier: Chantier;
};
const { chantier }: KeepAddedChantierButtonProps = $props();

const LABEL = "Move to my chantiers";
const keep = createKeepAddedChantierMutation({
  // It leaves for another section, maybe out of sight
  onSuccess: () => toasts.show(`Moved “${chantier.name}” to your chantiers`),
  onError: () =>
    toasts.show(`Could not move “${chantier.name}”`, { tone: "error" }),
});
</script>

<Button
  style="plain"
  size="xs"
  class="shrink-0 text-slate-300!"
  title={LABEL}
  aria-label="{LABEL}: {chantier.name}"
  disabled={keep.isPending}
  onclick={() => keep.mutate(chantier.id)}
>
  <IconPlus class="self-center" />
  <!-- Only its icon in a narrow list, for the names to stay readable -->
  <span class="hidden @3xl:inline">{LABEL}</span>
</Button>
