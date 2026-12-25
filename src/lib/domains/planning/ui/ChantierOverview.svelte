<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { dateToTodaiDate } from "#core/time";
import {
  createPeopleFilter,
  PeopleRow,
  PressedPeopleChip,
  peopleTicketsQueryOptions,
} from "#domains/people";
import Button from "#shared/ui/atoms/Button.svelte";
import IconArrowDownTray from "#shared/ui/icons/IconArrowDownTray.svelte";
import IconRectangleStack from "#shared/ui/icons/IconRectangleStack.svelte";
import { Selection } from "#shared/utils/selection.svelte.ts";
import { notionDatabaseQueryOptions } from "../api/queries";
import { peopleOfChantier, ticketsByChantier } from "../model/chantierPeople";
import {
  ADDED,
  chantierSections,
  dismissedChantiers,
} from "../model/chantiers";
import { columnLabel } from "../model/notionPages";
import type { Chantier } from "../model/types";
import { createAddedActions } from "../state/addedActions.svelte";
import { createAddedLead } from "../state/addedLead.svelte";
import AddedChantiersBar from "./AddedChantiersBar.svelte";
import AddedLeadSelect from "./AddedLeadSelect.svelte";
import ChantierItem from "./ChantierItem.svelte";
import ChantiersNotionLine from "./ChantiersNotionLine.svelte";
import ChantierUpsertModal from "./ChantierUpsertModal.svelte";
import DismissedChantiers from "./DismissedChantiers.svelte";
import NotionSuggestions from "./NotionSuggestions.svelte";
import PlanningOverview from "./PlanningOverview.svelte";

type ChantierOverviewProps = {
  chantiers: readonly Chantier[];
  /** Who the user is in Notion, if the workspace is connected to it. */
  userId: string | undefined;
  /** Picks some in Notion: only among `pageIds`, if set. */
  onImport: (pageIds?: string[]) => void;
  /** To change the database of the chantiers in Notion, or its columns. */
  onSetup: () => void;
};
const { chantiers, userId, onImport, onSetup }: ChantierOverviewProps =
  $props();

const isConnected = $derived(!!userId);
const notion = createQuery(() => notionDatabaseQueryOptions);
const setup = $derived(notion.data ?? null);
const sections = $derived(chantierSections(chantiers, setup));
const peopleTickets = createQuery(() => peopleTicketsQueryOptions(null));
const byChantier = $derived(
  ticketsByChantier(peopleTickets.data ?? [], chantiers),
);
const people = createPeopleFilter(() => [...byChantier.values()].flat());
const lead = createAddedLead(
  () => sections,
  () => userId,
);
const addedShown = $derived(
  lead.sections.find(({ key }) => key === ADDED)?.items ?? [],
);
const selection = new Selection(() => addedShown.map(({ id }) => id));
const added = createAddedActions();
const suggestions = $derived(isConnected ? (setup?.suggestions ?? []) : []);
const today = $derived(dateToTodaiDate(new Date()));

let creating = $state(false);
</script>

<!-- Once known whether they're by status: they'd move otherwise -->
{#if !notion.isPending}
<PlanningOverview
  title="Chantiers"
  subtitle="Bodies of work that tickets are part of, whenever they're planned."
  createLabel="New chantier"
  onCreate={() => (creating = true)}
  sections={lead.sections}
  empty={{
    title: "No chantiers yet",
    hint: "Create one, then add tickets to it from its page or from their menu.",
    icon: IconRectangleStack,
  }}
>
  {#snippet actions()}
    <PressedPeopleChip filter={people} />
    <Button
      variant="secondary"
      icon={IconArrowDownTray}
      onclick={() => onImport()}
    >
      Import from Notion
    </Button>
  {/snippet}
  {#snippet item(chantier)}
    <ChantierItem
      {chantier}
      {today}
      {selection}
      actions={added}
      people={peopleTickets.data &&
        peopleOfChantier(byChantier.get(chantier.id) ?? [], people)}
    />
  {/snippet}
  {#snippet toolbar(key)}
    {#if key === ADDED && addedShown.length > 0}
      <AddedChantiersBar chantiers={addedShown} {selection} actions={added}>
        {#snippet filter()}
          {#if lead.options.length > 0}
            <AddedLeadSelect
              {lead}
              label={setup
                ? columnLabel(setup, setup.database.leadColumn, "Lead")
                : "Lead"}
            />
          {/if}
        {/snippet}
      </AddedChantiersBar>
    {/if}
  {/snippet}
  {#snippet footer(key)}
    {#if key === ADDED}
      <DismissedChantiers
        chantiers={dismissedChantiers(chantiers)}
        actions={added}
      />
    {/if}
  {/snippet}
  <PeopleRow filter={people} />
  {#if setup}
    <ChantiersNotionLine {setup} {isConnected} {onSetup} />
  {/if}
  <NotionSuggestions
    pages={suggestions}
    onReview={() => onImport(suggestions.map(({ pageId }) => pageId))}
  />
</PlanningOverview>
{/if}
{#if creating}
  <ChantierUpsertModal bind:show={creating} />
{/if}
