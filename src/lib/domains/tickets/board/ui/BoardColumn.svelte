<script lang="ts">
import type { UUID } from "node:crypto";
import type { Tag } from "#domains/tags";
import KanbanColumn from "#shared/ui/organisms/KanbanColumn.svelte";
import List from "#shared/ui/organisms/List.svelte";
import type { Tone } from "#shared/ui/props.ts";
import { formatEstimates } from "../../model/estimates";
import type { Placement, Ticket, TicketScope } from "../../model/types";
import { isLong, TicketGroups } from "../../state/ticketGroups.svelte";
import ShowMoreTickets from "../../ui/ShowMoreTickets.svelte";
import { type BoardColumn, COLUMN_TITLES } from "../model/board";
import BoardCard from "./BoardCard.svelte";
import { BOARD_DROP_GROUP } from "./dragging";

type BoardColumnProps = {
  column: BoardColumn;
  /** Its tickets shown, in the view's order. */
  tickets: readonly Ticket[];
  /** The view the board is of. */
  scope: TicketScope;
  tags: readonly Tag[];
  /** Whether tickets can be dropped next to its cards, to reorder them: only when all of them are shown. */
  reorderable: boolean;
  /** Whose tickets they are, if not everyone's: see `PeopleFilter`. */
  filter?: string;
  /** Called with each ticket dropped on it: next to one of its cards (`next`) if dropped on it, else anywhere. */
  onDrop: (
    droppedId: Ticket["id"],
    next?: { targetId: Ticket["id"]; placement: Placement },
  ) => void;
  /** Moves one of its tickets to another column, from its menu. */
  onMove: (ticket: Ticket, column: BoardColumn) => void;
};
const {
  column,
  tickets,
  scope,
  tags,
  reorderable,
  filter,
  onDrop,
  onMove,
}: BoardColumnProps = $props();

/** Its color, and what it says while empty. */
const COLUMNS: Record<BoardColumn, { tone: Tone; hint: string }> = {
  todo: { tone: "neutral", hint: "Nothing left to start." },
  urgent: { tone: "danger", hint: "Drop what can’t wait." },
  doing: { tone: "info", hint: "Drop what you’re on." },
  done: { tone: "success", hint: "Drop or check off what’s finished." },
};
const title = $derived(COLUMN_TITLES[column]);
const { tone, hint } = $derived(COLUMNS[column]);
const estimate = $derived(
  formatEstimates(tickets.map((ticket) => ticket.estimate)),
);

const groups = new TicketGroups(
  () => tickets,
  () => filter,
);
const isLimited = $derived(column === "done" || isLong(scope));
const shown = $derived(isLimited ? groups.shown : tickets);
</script>

{#snippet detail()}<span title="Estimated">{estimate}</span>{/snippet}

<!-- Takes the tickets dropped anywhere but on its cards: they then go after its last one -->
<KanbanColumn
  {title}
  {tone}
  {hint}
  count={tickets.length}
  countLabel={`${tickets.length} tickets`}
  detail={estimate ? detail : undefined}
  accepts={BOARD_DROP_GROUP}
  onDrop={({ id }) => onDrop(id as UUID)}
>
  <List items={shown} gap="sm" label={title}>
    {#snippet item(ticket)}
      <BoardCard
        item={ticket}
        {scope}
        {tags}
        {column}
        onDrop={reorderable
          ? (id, placement) => onDrop(id, { targetId: ticket.id, placement })
          : undefined}
        onMove={(to) => onMove(ticket, to)}
      />
    {/snippet}
  </List>
  {#if isLimited}
    <ShowMoreTickets {groups} />
  {/if}
</KanbanColumn>
