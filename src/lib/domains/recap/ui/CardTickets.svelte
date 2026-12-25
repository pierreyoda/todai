<script lang="ts">
import Divider from "#shared/ui/atoms/Divider.svelte";
import Dot from "#shared/ui/atoms/Dot.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import List from "#shared/ui/organisms/List.svelte";
import { inProgressOf } from "../model/recap";
import type { RecapTicket } from "../model/types";
import { plural } from "../model/words";
import OpenPageButton from "./OpenPageButton.svelte";
import ShowMore from "./ShowMore.svelte";

/** The tickets of a card that aren't done: the first ones in progress, then all of them once asked for. */
type CardTicketsProps = {
  tickets: readonly RecapTicket[];
  onOpen: (id: RecapTicket["id"]) => void;
  /** With the ticket under the pointer or that the keyboard is on, then `null` once there's none. */
  onPoint: (id: RecapTicket["id"] | null) => void;
};
const { tickets, onOpen, onPoint }: CardTicketsProps = $props();

const FIRST = 2;

let open = $state(false);
const inProgress = $derived(inProgressOf(tickets));
const all = $derived([
  ...inProgress,
  ...tickets.filter(({ status }) => status === "toDo"),
]);
const first = $derived(inProgress.slice(0, FIRST));
const shown = $derived(open ? all : first);
const hidden = $derived(all.length - first.length);
</script>

{#if all.length > 0}
  <Divider strength="subtle" />
  {#if shown.length > 0}
    <!-- Its dots are aligned with what's around it -->
    <List
      class="-mx-2"
      onpointerleave={() => onPoint(null)}
      onfocusout={() => onPoint(null)}
    >
      {#each shown as ticket (ticket.id)}
        {#snippet status()}
          <Dot tone={ticket.status === "inProgress" ? "info" : "neutral"} />
        {/snippet}
        {#snippet actions()}
          <OpenPageButton {ticket} />
        {/snippet}
        <ListItem
          size="xs"
          leading={status}
          title={ticket.title || "Untitled"}
          actions={ticket.page?.url ? actions : undefined}
          onclick={() => onOpen(ticket.id)}
          onpointerenter={() => onPoint(ticket.id)}
          onfocusin={({ target }) => {
            // Not once back from its window, after a click
            if (target instanceof Element && target.matches(":focus-visible"))
              onPoint(ticket.id);
          }}
        />
      {/each}
    </List>
  {/if}
  {#if hidden > 0}
    <!-- Above what picks the card -->
    <ShowMore
      bind:open
      class={["relative -my-1 self-start", shown.length > 0 ? "ml-2.5" : "-ml-1.5"]}
    >
      {#if open}
        Show less
      {:else if first.length > 0}
        {hidden} more
      {:else}
        Show {plural(hidden, "ticket")}
      {/if}
    </ShowMore>
  {/if}
{/if}
