<script lang="ts">
import type { Chantier } from "#domains/planning";
import Dot from "#shared/ui/atoms/Dot.svelte";
import Pressable from "#shared/ui/atoms/Pressable.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import KanbanCard from "#shared/ui/organisms/KanbanCard.svelte";
import type { RecapTicket } from "../model/types";
import type { ChantierFocus } from "../state/chantierFocus.svelte";
import OpenPageButton from "./OpenPageButton.svelte";

/** A ticket, which opens it, with its chantier, which makes it stand out. */
type TicketCardProps = {
  ticket: RecapTicket;
  chantier: Chantier | null;
  focus: ChantierFocus;
  onOpen: (id: RecapTicket["id"]) => void;
};
const { ticket, chantier, focus, onOpen }: TicketCardProps = $props();

const isPinned = $derived(!!chantier && focus.pinned === chantier.id);
</script>

{#snippet actions()}
  <OpenPageButton {ticket} />
{/snippet}

<!-- The pointer only shows more of what the button of the chantier does -->
<KanbanCard
  title={ticket.title || "Untitled"}
  titleLines={2}
  headingLevel={4}
  onOpen={() => onOpen(ticket.id)}
  actions={ticket.page?.url ? actions : undefined}
  hideActions
  selected={isPinned}
  color={chantier?.color}
  muted={chantier?.isDismissed || ticket.status === "cancelled"}
  faded={focus.isFaded(chantier?.id ?? null)}
  onpointerenter={() => chantier && focus.hover(chantier.id)}
  onpointerleave={() => focus.hover(null)}
>
  {#snippet meta()}
    {#if chantier}
      <Pressable
        shape="pill"
        class="-ml-1.5 min-h-6 max-w-full"
        title={chantier.name}
        aria-pressed={isPinned}
        onclick={() => focus.toggle(chantier.id)}
      >
        <Dot color={chantier.color} />
        <Text as="span" size="small" level="muted" truncate>{chantier.name}</Text>
      </Pressable>
    {:else}
      <Text as="span" size="small" level="muted">No chantier</Text>
    {/if}
  {/snippet}
</KanbanCard>
