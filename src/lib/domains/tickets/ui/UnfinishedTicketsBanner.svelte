<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Day } from "#core/time";
import { addDays, formatDay } from "#core/time";
import type { Tag } from "#domains/tags";
import { activeWorkspaceQueryOptions } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import TagLabel from "#shared/ui/molecules/TagLabel.svelte";
import Banner from "#shared/ui/organisms/Banner.svelte";
import List from "#shared/ui/organisms/List.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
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
  <Banner
    label="Unfinished tickets"
    icon={IconCalendar}
    title={`${tickets.length} unfinished ${tickets.length === 1 ? "ticket" : "tickets"}`}
    detail={`from the last ${UNFINISHED_TICKETS_LOOKBACK_DAYS} days`}
    collapsible
    onDismiss={dismiss}
    dismissLabel="Hide until tomorrow"
    error={moveTickets.isError
      ? `Could not move them: ${String(moveTickets.error)}`
      : undefined}
    class="mx-2 mb-2"
  >
    {#snippet actions()}
      <Button
        variant="secondary"
        size="sm"
        disabled={moveTickets.isPending}
        onclick={() => moveTickets.mutate(tickets)}
      >
        Move all to today
      </Button>
    {/snippet}
    <!-- Scrolls on its own past a few days, so that the day's tickets stay in view -->
    <ScrollArea padding="sm" class="-m-2 max-h-72">
      <Stack>
        {#each ticketsByDay as [ticketDay, dayTickets] (ticketDay)}
          <Section
            level={3}
            size="caption"
            gap="none"
            title={ticketDay === yesterday ? "Yesterday" : formatDay(ticketDay)}
          >
            <List items={dayTickets} class="-mx-2">
              {#snippet item(ticket)}
                {@const ticketTags = tagsOf(ticket)}
                {#snippet tagList()}
                  <Inline as="ul" role="list" aria-label="Tags">
                    {#each ticketTags as { id, name, color } (id)}
                      <li class="flex"><TagLabel {name} {color} level="muted" /></li>
                    {/each}
                  </Inline>
                {/snippet}
                <ListItem
                  size="sm"
                  title={ticket.title}
                  trailing={ticketTags.length > 0 ? tagList : undefined}
                  showActions
                >
                  {#snippet actions()}
                    <Button
                      variant="ghost"
                      size="xs"
                      icon={IconSun}
                      aria-label={`Move to today: “${ticket.title}”`}
                      disabled={moveTickets.isPending}
                      onclick={() => moveTickets.mutate([ticket])}
                    >
                      Move to today
                    </Button>
                  {/snippet}
                </ListItem>
              {/snippet}
            </List>
          </Section>
        {/each}
      </Stack>
    </ScrollArea>
  </Banner>
{/if}
