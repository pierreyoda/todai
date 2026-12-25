<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { slide } from "svelte/transition";
import type { Day } from "#core/time";
import { addDays, formatDay } from "#core/time";
import type { Tag } from "#domains/tags";
import { activeWorkspaceQueryOptions } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import { createMoveTicketsMutation } from "../api/mutations";
import { unfinishedTicketsQueryOptions } from "../api/queries";
import { UNFINISHED_TICKETS_LOOKBACK_DAYS } from "../model/constants";
import type { DayTicket, Ticket } from "../model/types";

/** Offers to move to `day` the tickets left unfinished in the days before it: all at once, or picked one by one. */
type UnfinishedTicketsBannerProps = {
  day: Day;
  tags: readonly Tag[];
};
const { day, tags }: UnfinishedTicketsBannerProps = $props();

const unfinished = createQuery(() => unfinishedTicketsQueryOptions(day));
const tickets = $derived(unfinished.data ?? []);

const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const workspaceId = $derived(activeWorkspace.data?.id);

/** Hidden until the next day, per workspace, on this machine only: holds the day it was hidden on. */
const storageKey = (workspaceId: string) =>
  `todai:unfinished-tickets-dismissed:${workspaceId}`;
const readDismissedOn = (workspaceId: string) => {
  try {
    return localStorage.getItem(storageKey(workspaceId));
  } catch {
    return null;
  }
};
/** The workspaces it was hidden for since the page was opened. */
let dismissedNow = $state<string[]>([]);
const dismissed = $derived(
  !workspaceId ||
    dismissedNow.includes(workspaceId) ||
    readDismissedOn(workspaceId) === day,
);
const dismiss = () => {
  if (!workspaceId) return;
  dismissedNow = [...dismissedNow, workspaceId];
  try {
    localStorage.setItem(storageKey(workspaceId), day);
  } catch {
    // Only until the page is opened again, then
  }
};

const shown = $derived(!dismissed && tickets.length > 0);

let expanded = $state(false);
const listId = $props.id();

const moveTickets = createMoveTicketsMutation(() => day);

/** Most recent day first; tickets keep their display order. */
const ticketsByDay = $derived.by(() => {
  const byDay = new Map<Day, DayTicket[]>();
  for (const ticket of tickets) {
    byDay.set(ticket.day, [...(byDay.get(ticket.day) ?? []), ticket]);
  }
  return [...byDay].reverse();
});
const yesterday = $derived(addDays(day, -1));

const tagsOf = (ticket: Ticket) =>
  tags.filter((tag) => ticket.tagIds.includes(tag.id));
</script>

{#if shown}
  <aside
    class="banner"
    aria-label="Unfinished tickets"
    transition:slide={{ duration: 200 }}
  >
    <div class="header">
      <span class="icon"><IconCalendar /></span>
      <p class="text">
        <span class="title">
          {tickets.length} unfinished {tickets.length === 1 ? "ticket" : "tickets"}
        </span>
        <span class="detail">
          from the last {UNFINISHED_TICKETS_LOOKBACK_DAYS} days
        </span>
      </p>
      <Button
        variant="ghost"
        size="sm"
        aria-expanded={expanded}
        aria-controls={expanded ? listId : undefined}
        onclick={() => (expanded = !expanded)}
      >
        {expanded ? "Hide" : "Review"}
        <svg
          class={["chevron", expanded && "open"]}
          viewBox="0 0 16 16"
          fill="currentColor"
          aria-hidden="true"
        >
          <path
            fill-rule="evenodd"
            d="M4.22 6.22a.75.75 0 0 1 1.06 0L8 8.94l2.72-2.72a.75.75 0 1 1 1.06 1.06l-3.25 3.25a.75.75 0 0 1-1.06 0L4.22 7.28a.75.75 0 0 1 0-1.06Z"
            clip-rule="evenodd"
          />
        </svg>
      </Button>
      <Button
        variant="secondary"
        size="sm"
        disabled={moveTickets.isPending}
        onclick={() => moveTickets.mutate(tickets)}
      >
        Move all to today
      </Button>
      <Button
        variant="ghost"
        size="xs"
        class="shrink-0 text-slate-400! hover:text-white!"
        aria-label="Hide until tomorrow"
        title="Hide until tomorrow"
        onclick={dismiss}
      >
        <IconXMark />
      </Button>
    </div>
    {#if moveTickets.isError}
      <p class="error" role="alert">
        Could not move them: {String(moveTickets.error)}
      </p>
    {/if}
    {#if expanded}
      <div id={listId} class="days" transition:slide={{ duration: 200 }}>
        {#each ticketsByDay as [ticketDay, dayTickets] (ticketDay)}
          <section>
            <h3 class="day">
              {ticketDay === yesterday ? "Yesterday" : formatDay(ticketDay)}
            </h3>
            <ul>
              {#each dayTickets as ticket (ticket.id)}
                {@const ticketTags = tagsOf(ticket)}
                <li class="ticket">
                  <span class="ticket-title" title={ticket.title}>{ticket.title}</span>
                  {#if ticketTags.length > 0}
                    <ul class="tags" aria-label="Tags">
                      {#each ticketTags as tag (tag.id)}
                        <li class="tag">
                          <span class="tag-color" style:background-color={tag.color}></span>
                          {tag.name}
                        </li>
                      {/each}
                    </ul>
                  {/if}
                  <Button
                    variant="ghost"
                    size="xs"
                    class="move"
                    aria-label={`Move “${ticket.title}” to today`}
                    disabled={moveTickets.isPending}
                    onclick={() => moveTickets.mutate([ticket])}
                  >
                    <IconSun />
                    Move to today
                  </Button>
                </li>
              {/each}
            </ul>
          </section>
        {/each}
      </div>
    {/if}
  </aside>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .banner {
    @apply mx-2 mb-2 flex flex-col rounded-xl bg-white/3 ring-1 ring-white/10;
  }

  .header {
    @apply flex items-center gap-2 px-3.5 py-2.5;
  }

  .icon {
    @apply mr-1 grid size-8 shrink-0 place-items-center rounded-full bg-pink-400/12 text-pink-400;

    > :global(svg) {
      @apply size-4;
    }
  }

  .text {
    @apply flex min-w-0 flex-1 flex-wrap items-baseline gap-x-1.5 text-sm/5;
  }

  .title {
    @apply font-medium text-white;
  }

  .detail {
    @apply text-slate-400;
  }

  .chevron {
    @apply size-4 self-center transition-transform motion-reduce:transition-none;
    &.open {
      @apply rotate-180;
    }
  }

  .error {
    @apply px-3.5 pb-2.5 text-sm text-red-400;
  }

  /* Scrolls on its own past a few days, so that the day's tickets stay in view */
  .days {
    @apply flex max-h-72 flex-col gap-2 overflow-y-auto border-t border-white/10 px-2 py-2;
  }

  .day {
    @apply px-2 pb-0.5 text-xs font-medium text-slate-400;
  }

  .ticket {
    @apply flex min-w-0 items-center gap-3 rounded-md py-1 pr-1 pl-2 transition-colors hover:bg-white/5;
  }

  .ticket-title {
    @apply min-w-0 flex-1 truncate text-sm text-white;
  }

  .tags {
    @apply flex shrink-0 items-center gap-2;
  }

  .tag {
    @apply flex items-center gap-1 text-xs text-slate-400;
  }

  .tag-color {
    @apply size-2 rounded-full;
  }

  /* Muted until its row is hovered: the list reads as a list first */
  .ticket :global(.move) {
    @apply shrink-0 text-slate-400 transition-colors;
    @apply flex items-center;
  }
  .ticket:hover :global(.move) {
    @apply text-white;
  }
</style>
