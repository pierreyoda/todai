<script lang="ts">
import { PlanningCharts } from "#domains/charts";
import type { Tag } from "#domains/tags";
import {
  type createScopeTickets,
  TicketBoard,
  TicketPanel,
  type TicketPeople,
  type TicketScope,
} from "#domains/tickets";
import ErrorState from "#shared/ui/organisms/ErrorState.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import { sidePanelTags } from "./sidePanelTags.svelte";
import type { TicketsView } from "./ticketsView.svelte";

/** The tickets of a page, as a list, as a board or in charts: the tags picked in the side panel filter them. */
type ScopeTicketsProps = {
  scope: TicketScope;
  /** Those of `scope`, with the tags counting them, and their links' statuses. */
  scopeTickets: ReturnType<typeof createScopeTickets>;
  view?: TicketsView;
  /** Whose tickets are shown, if the page lets the user choose. */
  people?: TicketPeople;
};
const {
  scope,
  scopeTickets,
  view = "list",
  people,
}: ScopeTicketsProps = $props();

const { tickets, tags } = $derived(scopeTickets);
let selectedTagId = $state<Tag["id"] | null>(null);
const selectTag = (id: Tag["id"] | null) => (selectedTagId = id);
/** Only the pages of the sprints and of the chantiers have charts, which are about all the tickets. */
const charted = $derived(
  view === "charts" && (scope.kind === "sprint" || scope.kind === "chantier")
    ? scope
    : undefined,
);
sidePanelTags.show(() =>
  charted
    ? undefined
    : {
        list: tags.isLoading
          ? "loading"
          : tags.error
            ? "error"
            : scopeTickets.scopeTags,
        selectedId: selectedTagId,
        onSelect: selectTag,
      },
);

const View = $derived(view === "board" ? TicketBoard : TicketPanel);
</script>

{#if charted}
  <PlanningCharts scope={charted} />
{:else if tags.isLoading}
  <LoadingState label="Loading the tags…" />
{:else if tags.error}
  <ErrorState title="Could not load the tags" />
{:else}
  <View
    {scope}
    {tickets}
    tags={scopeTickets.scopeTags}
    {selectedTagId}
    onSelectedTagChanged={selectTag}
    linksProblems={scopeTickets.linksProblems}
    {people}
  />
{/if}
