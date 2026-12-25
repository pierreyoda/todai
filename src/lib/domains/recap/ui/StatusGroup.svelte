<script lang="ts">
import type { Chantier } from "#domains/planning";
import Dot from "#shared/ui/atoms/Dot.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import type { RecapStatus, RecapTicket } from "../model/types";
import type { ChantierFocus } from "../state/chantierFocus.svelte";
import ShowMore from "./ShowMore.svelte";
import TicketCard from "./TicketCard.svelte";

/** The tickets of someone with the same status: only their number for the done and the cancelled ones, until asked for. */
type StatusGroupProps = {
  status: RecapStatus;
  tickets: readonly RecapTicket[];
  chantierOf: (ticket: RecapTicket) => Chantier | null;
  focus: ChantierFocus;
  onOpen: (id: RecapTicket["id"]) => void;
};
const { status, tickets, chantierOf, focus, onOpen }: StatusGroupProps =
  $props();

const FIRST = 10;
const TITLES = {
  inProgress: "In progress",
  toDo: "To do",
  done: "Done",
  cancelled: "Cancelled",
};
const TONES = {
  inProgress: "info",
  toDo: "neutral",
  done: "success",
  cancelled: "neutral",
} as const;

const canClose = $derived(
  (status === "done" || status === "cancelled") && tickets.length > 0,
);
let isOpen = $state(false);
let showsAll = $state(false);
const shown = $derived.by(() => {
  if (canClose && !isOpen) return [];
  return showsAll ? tickets : tickets.slice(0, FIRST);
});
</script>

{#snippet toggle()}
  <ShowMore
    bind:open={isOpen}
    class="-my-1"
    label={`${isOpen ? "Hide" : "Show"} the ${status} tickets`}
  >
    {isOpen ? "Hide" : "Show"}
  </ShowMore>
{/snippet}

<Section
  title={TITLES[status]}
  level={3}
  size="caption"
  count={tickets.length}
  gap="sm"
  class="mt-1"
  actions={canClose ? toggle : undefined}
>
  {#snippet leading()}
    <Dot tone={TONES[status]} />
  {/snippet}
  {#if shown.length > 0}
    <List gap="sm">
      {#each shown as ticket (ticket.id)}
        <li>
          <TicketCard {ticket} chantier={chantierOf(ticket)} {focus} {onOpen} />
        </li>
      {/each}
    </List>
    {#if tickets.length > FIRST}
      <ShowMore bind:open={showsAll} class="self-start">
        {showsAll ? "Show less" : `Show ${tickets.length - FIRST} more`}
      </ShowMore>
    {/if}
  {/if}
</Section>
