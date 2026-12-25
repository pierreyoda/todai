<script lang="ts">
import type { Chantier } from "#domains/planning";
import Link from "#shared/ui/atoms/Link.svelte";
import Chip from "#shared/ui/molecules/Chip.svelte";
import { resolve } from "$app/paths";

/** The chantier that the user picked, with who's on it. */
type PinnedChantierProps = {
  chantier: Chantier;
  /** How they're called. */
  people: readonly string[];
  onClear: () => void;
};
const { chantier, people, onClear }: PinnedChantierProps = $props();

const names = $derived(people.join(", "));
</script>

<div role="status" class="flex max-w-full min-w-0">
  <Chip
    label={chantier.name}
    color={chantier.color}
    detail={names}
    title={`${chantier.name}: ${names}`}
    removeLabel="Clear (Esc)"
    onRemove={onClear}
  >
    {#snippet trailing()}
      <Link
        tone="neutral"
        href={resolve("/(workspace)/chantiers/[id]", { id: chantier.id })}
        aria-label={`Open ${chantier.name}`}
        class="ml-1 shrink-0"
      >
        Open
      </Link>
    {/snippet}
  </Chip>
</div>
