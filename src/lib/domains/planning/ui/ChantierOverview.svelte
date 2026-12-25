<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { dateToTodaiDate } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import IconArrowDownTray from "#shared/ui/icons/IconArrowDownTray.svelte";
import { Selection } from "#shared/utils/selection.svelte.ts";
import { resolve } from "$app/paths";
import { notionDatabaseQueryOptions } from "../api/queries";
import {
  ADDED,
  chantierSections,
  dismissedChantiers,
  isLate,
} from "../model/chantiers";
import {
  columnLabel,
  describeLeads,
  describeTypes,
  formatDueDay,
} from "../model/notionPages";
import type { Chantier } from "../model/types";
import { createAddedActions } from "../state/addedActions.svelte";
import { createAddedLead } from "../state/addedLead.svelte";
import AddedChantierActions from "./AddedChantierActions.svelte";
import AddedChantierPick from "./AddedChantierPick.svelte";
import AddedChantiersBar from "./AddedChantiersBar.svelte";
import AddedLeadSelect from "./AddedLeadSelect.svelte";
import ChantiersNotionLine from "./ChantiersNotionLine.svelte";
import ChantierUpsertModal from "./ChantierUpsertModal.svelte";
import DismissedChantiers from "./DismissedChantiers.svelte";
import NotionSuggestions from "./NotionSuggestions.svelte";
import PlanningOverview from "./PlanningOverview.svelte";
import PlanningProgress from "./PlanningProgress.svelte";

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
const lead = createAddedLead(
  () => sections,
  () => userId,
);
const addedShown = $derived(
  lead.sections.find(({ key }) => key === ADDED)?.items ?? [],
);
const selection = new Selection(() => addedShown.map(({ id }) => id));
const isSelecting = $derived(selection.ids.length > 0);
const added = createAddedActions();
const id = $props.id();
const pickId = (chantier: Chantier) => `${id}-pick-${chantier.id}`;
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
  empty="No chantiers yet. Create one, then add tickets to it from its page or from their menu."
  hrefOf={({ id }) => resolve("/(workspace)/chantiers/[id]", { id })}
  selectable={(chantier) =>
    isSelecting && chantier.fromSprint
      ? { inputId: pickId(chantier), picked: selection.has(chantier.id) }
      : undefined}
>
  {#snippet actions()}
    <Button variant="secondary" onclick={() => onImport()}>
      <IconArrowDownTray class="self-center" />
      Import from Notion
    </Button>
  {/snippet}
  {#snippet itemLeading(chantier)}
    {#if chantier.fromSprint}
      <AddedChantierPick
        id={pickId(chantier)}
        {chantier}
        picked={selection.has(chantier.id)}
        {isSelecting}
        onToggle={(options) => selection.toggle(chantier.id, options)}
      />
    {/if}
  {/snippet}
  {#snippet item(chantier)}
    {#if !chantier.fromSprint}
      <span class="color" style:background-color={chantier.color}></span>
    {/if}
    {@const page = chantier.notion?.page}
    <span class="text">
      <span class="name">{chantier.name}</span>
      {#if chantier.notion && !chantier.notion.isAvailable}
        <span class="details text-amber-300!">
          Its page isn't available in Notion anymore
        </span>
      {:else if page}
        {@const details = [describeTypes(page), describeLeads(page)].filter(Boolean)}
        {#if details.length > 0}
          <span class="details">{details.join(" · ")}</span>
        {/if}
      {/if}
    </span>
    {#if page?.dueDay}
      {@const late = isLate(chantier, today)}
      <span class={["due", late && "late"]}>
        {late ? "Was due" : "Due"}
        {formatDueDay(page.dueDay)}
      </span>
    {/if}
    <span class="progress">
      <PlanningProgress progress={chantier} color={chantier.color} />
    </span>
  {/snippet}
  {#snippet itemAction(chantier)}
    {#if chantier.fromSprint}
      <AddedChantierActions {chantier} actions={added} />
    {/if}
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

<style lang="postcss">
  @reference "tailwindcss";

  .color {
    @apply size-3 shrink-0 rounded-sm;
  }

  .text {
    @apply flex min-w-0 flex-1 flex-col;
  }

  .name {
    @apply truncate text-sm/6 font-medium text-white;
  }

  .details {
    @apply truncate text-xs/5 text-slate-400;
  }

  .due {
    @apply shrink-0 text-xs/5 whitespace-nowrap text-slate-400;
  }

  .late {
    @apply text-red-400;
  }

  /* As wide for all, so that the bars line up, with room for hundreds of tickets on two lines: shorter bars in a narrow list */
  .progress {
    @apply w-72 shrink-0 [--progress-width:--spacing(24)];
    @apply @3xl:w-84 @4xl:w-96 @4xl:[--progress-width:--spacing(32)];
  }
</style>
