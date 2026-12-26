<script lang="ts">
import type { Snippet } from "svelte";
import {
  PeopleRow,
  PressedPeopleChip,
  PressedPeopleTotal,
} from "#domains/people";
import type { LitShares, ProgressSpot } from "#domains/planning";
import {
  createPointedTicket,
  createScopeTickets,
  createTicketPeople,
  type TicketScope,
  ticketToShow,
} from "#domains/tickets";
import IconBars3BottomLeft from "#shared/ui/icons/IconBars3BottomLeft.svelte";
import IconChartBar from "#shared/ui/icons/IconChartBar.svelte";
import IconClipboardDocumentCheck from "#shared/ui/icons/IconClipboardDocumentCheck.svelte";
import SegmentedControl from "#shared/ui/molecules/SegmentedControl.svelte";
import Page from "#shared/ui/wrappers/Page.svelte";
import ScopeTickets from "./ScopeTickets.svelte";
import { ticketsView } from "./ticketsView.svelte";

/** The page of a sprint, or of a chantier: what it is, then its tickets, as a list, as a board or in charts. */
type PlanningPageProps = {
  /** Set once: another one's page must be another component. */
  scope: TicketScope;
  header: Snippet<[HeaderParts]>;
};
/** What the header of the page is to show, besides what it is. */
type HeaderParts = {
  /** Its buttons: whose tickets are shown, and how. */
  actions: Snippet;
  /** After its progress: how far the tickets of those who are pressed are. */
  progress: Snippet;
  /** What they take of its progress, if some are pressed. */
  lit: LitShares | undefined;
  /** Where the pointed ticket is in its progress, if any. */
  spot: ProgressSpot | undefined;
};
const { scope, header }: PlanningPageProps = $props();

// svelte-ignore state_referenced_locally: set once
const scopeTickets = createScopeTickets(scope);
const people = createTicketPeople(() => scopeTickets.tickets.data ?? []);
const pointed = createPointedTicket(
  () => scope,
  () => scopeTickets.tickets.data ?? [],
  people.isShown,
);

const VIEWS = [
  { value: "list", label: "List", icon: IconBars3BottomLeft },
  { value: "board", label: "Board", icon: IconClipboardDocumentCheck },
  { value: "charts", label: "Charts", icon: IconChartBar },
] as const;

/** They're about all the tickets: the filters come back with the list or the board. */
const isCharts = $derived(ticketsView.current === "charts");

$effect(() => {
  // No chart can show it
  if (isCharts && ticketToShow.in(scope)) ticketsView.current = "list";
});
</script>

{#snippet actions()}
  {#if !isCharts}<PressedPeopleChip filter={people.filter} />{/if}
  <SegmentedControl
    label="Show the tickets as"
    options={VIEWS}
    value={ticketsView.current}
    onPick={(view) => (ticketsView.current = view)}
  />
{/snippet}

{#snippet progress()}
  {#if !isCharts}<PressedPeopleTotal filter={people.filter} />{/if}
{/snippet}

<Page padding="none" gap="none" scroll={false}>
  {@render header({
    actions,
    progress,
    lit: isCharts ? undefined : people.lit,
    spot: pointed.spot,
  })}
  {#if !isCharts}
    <PeopleRow filter={people.filter} class="mx-5 mt-3" />
  {/if}
  <div class="flex min-h-0 flex-1" {@attach pointed.watch}>
    <ScopeTickets {scope} {scopeTickets} view={ticketsView.current} {people} />
  </div>
</Page>
