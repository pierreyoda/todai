<script lang="ts">
import type { Snippet } from "svelte";
import type { ProgressSpot } from "#domains/planning";
import {
  createPointedTicket,
  createScopeTickets,
  type TicketScope,
} from "#domains/tickets";
import IconBars3BottomLeft from "#shared/ui/icons/IconBars3BottomLeft.svelte";
import IconClipboardDocumentCheck from "#shared/ui/icons/IconClipboardDocumentCheck.svelte";
import SegmentedControl from "#shared/ui/molecules/SegmentedControl.svelte";
import Page from "#shared/ui/wrappers/Page.svelte";
import ScopeTickets from "./ScopeTickets.svelte";
import { ticketsView } from "./ticketsView.svelte";

/** The page of a sprint, or of a chantier: what it is, then its tickets, as a list or as a board. */
type PlanningPageProps = {
  /** Set once: another one's page must be another component. */
  scope: TicketScope;
  /** What it is, with the buttons it's given: how to show its tickets. Also given where the pointed ticket is, if any. */
  header: Snippet<[Snippet, ProgressSpot | undefined]>;
};
const { scope, header }: PlanningPageProps = $props();

// svelte-ignore state_referenced_locally: set once
const scopeTickets = createScopeTickets(scope);
const pointed = createPointedTicket(
  () => scope,
  () => scopeTickets.tickets.data ?? [],
);

const VIEWS = [
  { value: "list", label: "List", icon: IconBars3BottomLeft },
  { value: "board", label: "Board", icon: IconClipboardDocumentCheck },
] as const;
</script>

{#snippet viewToggle()}
  <SegmentedControl
    label="Show the tickets as"
    options={VIEWS}
    value={ticketsView.current}
    onPick={(view) => (ticketsView.current = view)}
  />
{/snippet}

<Page padding="none" gap="none" scroll={false}>
  {@render header(viewToggle, pointed.spot)}
  <div class="flex min-h-0 flex-1" {@attach pointed.watch}>
    <ScopeTickets {scope} {scopeTickets} view={ticketsView.current} />
  </div>
</Page>
