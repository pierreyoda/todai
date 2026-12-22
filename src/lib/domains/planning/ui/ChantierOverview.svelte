<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { dateToTodaiDate } from "#core/time";
import Button from "#shared/ui/Button.svelte";
import IconArrowDownTray from "#shared/ui/icons/IconArrowDownTray.svelte";
import { resolve } from "$app/paths";
import { notionDatabaseQueryOptions } from "../api/queries";
import { ADDED, chantierSections, isLate } from "../model/chantiers";
import {
  columnLabel,
  describeLeads,
  describeTypes,
  formatDueDay,
} from "../model/notionPages";
import type { Chantier } from "../model/types";
import { createAddedLead } from "../state/addedLead.svelte";
import AddedLeadSelect from "./AddedLeadSelect.svelte";
import ChantiersNotionLine from "./ChantiersNotionLine.svelte";
import ChantierUpsertModal from "./ChantierUpsertModal.svelte";
import KeepAddedChantierButton from "./KeepAddedChantierButton.svelte";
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
>
  {#snippet actions()}
    <Button style="outline" onclick={() => onImport()}>
      <IconArrowDownTray class="self-center" />
      Import from Notion
    </Button>
  {/snippet}
  {#snippet item(chantier)}
    <span class="color" style:background-color={chantier.color}></span>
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
      <KeepAddedChantierButton {chantier} />
    {/if}
  {/snippet}
  {#snippet filter(key)}
    {#if key === ADDED && lead.options.length > 0}
      <div class="mb-2">
        <AddedLeadSelect
          {lead}
          label={setup
            ? columnLabel(setup, setup.database.leadColumn, "Lead")
            : "Lead"}
        />
      </div>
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

  /* As wide for all, so that the bars line up */
  .progress {
    @apply w-72 shrink-0;
  }
</style>
