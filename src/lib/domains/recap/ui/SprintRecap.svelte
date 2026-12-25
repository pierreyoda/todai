<script lang="ts">
import type { UUID } from "node:crypto";
import { dateToTodaiDate } from "#core/time";
import type { Chantier, Sprint } from "#domains/planning";
import {
  createTicketSync,
  describeObstacle,
  TicketSyncStartModal,
  TicketWindow,
} from "#domains/tickets";
import Button from "#shared/ui/atoms/Button.svelte";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import SegmentedControl from "#shared/ui/molecules/SegmentedControl.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import {
  chantierCards,
  chantiersById,
  groupByChantier,
  peopleByChantier,
} from "../model/chantiers";
import { findGap } from "../model/gaps";
import { inProgressOf } from "../model/recap";
import type { Recap, RecapColumn as RecapColumnData } from "../model/types";
import { describeDays, plural, shortNames } from "../model/words";
import { ChantierFocus } from "../state/chantierFocus.svelte";
import { recapView } from "../state/recapView.svelte";
import ChantierCards from "./ChantierCards.svelte";
import PinnedChantier from "./PinnedChantier.svelte";
import RecapColumn from "./RecapColumn.svelte";
import RecapGapState from "./RecapGapState.svelte";
import RecapGrid from "./RecapGrid.svelte";
import RecapTotal from "./RecapTotal.svelte";
import SprintMenu from "./SprintMenu.svelte";
import StatusGroups from "./StatusGroups.svelte";

/** Who works on what in a sprint, kept up to date with Notion. */
type SprintRecapProps = {
  sprints: readonly Sprint[];
  sprint: Sprint;
  onPick: (id: UUID) => void;
  recap: Recap;
  chantiers: readonly Chantier[];
  /** Whether the workspace has a synced ticket. */
  hasSynced: boolean;
  /** The database of the tickets in Notion, if it's set. */
  database: { title: string; peopleColumn: unknown } | null;
};
const {
  sprints,
  sprint,
  onPick,
  recap,
  chantiers,
  hasSynced,
  database,
}: SprintRecapProps = $props();

const today = $derived(dateToTodaiDate(new Date()));
const scope = $derived({ kind: "sprint", id: sprint.id } as const);
const sync = createTicketSync(
  () => scope,
  () => sprint,
);
const gap = $derived(
  findGap({
    sprint,
    recap,
    hasSynced,
    isConnected: sync.isNotionConnected,
    hasPeopleColumn: !database || !!database.peopleColumn,
  }),
);
let starting = $state(false);
let openTicketId = $state<UUID | null>(null);
const onOpen = (id: UUID) => (openTicketId = id);

const LAYOUTS = [
  { value: "chantier", label: "By chantier" },
  { value: "status", label: "By status" },
  { value: "grid", label: "Grid" },
] as const;

const known = $derived(chantiersById(chantiers));
const columns = $derived(
  recap.columns.map((column) => {
    const chantierCount = groupByChantier(column.tickets, known).filter(
      ({ chantier }) => chantier,
    ).length;
    return { column, chantierCount };
  }),
);
const { layout, onlyInProgress } = $derived(recapView);
const emptyTextOf = ({ tickets, counts }: RecapColumnData) => {
  if (tickets.length === 0) return "Nothing in this sprint";
  return onlyInProgress && counts.inProgress === 0
    ? "Nothing in progress"
    : null;
};
const people = $derived(
  recap.columns.flatMap(({ person }) => (person ? [person] : [])),
);
const peopleOf = $derived(peopleByChantier(recap.columns));
const names = $derived(shortNames(people));

const shownChantiers = $derived(
  new Set(
    recap.columns.flatMap(({ tickets }) =>
      (onlyInProgress ? inProgressOf(tickets) : tickets).flatMap(
        ({ chantierId }) => chantierId ?? [],
      ),
    ),
  ),
);
const focus = new ChantierFocus(() => shownChantiers);
const pinned = $derived(focus.pinned && known.get(focus.pinned));

const onkeydown = (event: KeyboardEvent) => {
  if (event.key !== "Escape" || event.defaultPrevented) return;
  if (!focus.pinned || layout === "grid") return;
  // It closes these first
  if (document.querySelector("dialog[open], [popover]:popover-open")) return;
  focus.clear();
};
</script>

<svelte:window {onkeydown} />

<header class="header">
  <div class="min-w-0 flex-1 basis-64">
    <h1 class="title">Team Recap</h1>
    <p class="subtitle">Who works on what, from the tickets in Notion</p>
  </div>
  <div class="actions">
    <SprintMenu {sprints} {sprint} {onPick} />
    {#if sync.isOn && sync.isNotionConnected}
      <Button
        variant="secondary"
        class="quiet-button"
        title={sync.checkedAt
          ? `Refresh (checked ${formatRelativeTime(sync.checkedAt).toLowerCase()})`
          : "Refresh"}
        aria-label="Refresh"
        disabled={sync.isRefreshing}
        onclick={sync.refresh}
      >
        <IconArrowPath
          class={["self-center", sync.isRefreshing && "motion-safe:animate-spin"]}
        />
      </Button>
    {/if}
    <Button
      variant="secondary"
      class="quiet-button"
      title="Choose who is in the recap"
      onclick={() => goto(`${resolve("/settings/team")}#recap-people`)}
    >
      <IconUsers class="self-center" />
      {plural(people.length, "person", "people")}
    </Button>
  </div>
</header>

{#if gap}
  <RecapGapState
    {gap}
    {sprint}
    database={database?.title ?? ""}
    onSync={() => (starting = true)}
  />
{:else}
  <div class="state">
    <RecapTotal total={recap.total} days={describeDays(sprint, today)} />
    {#if sync.isOn && sync.isNotionConnected}
      {#if sync.problem && !sync.isRefreshing}
        <p class="note attention" role="status">
          {sync.problem.text}
          {#if sync.checkedAt}
            · last checked {formatRelativeTime(sync.checkedAt).toLowerCase()}
          {/if}
          {#if sync.problem.fix === "integrations"}
            <a class="link" href={resolve("/settings/integrations")}>
              Open Integrations
            </a>
          {/if}
        </p>
      {/if}
      {#if sync.obstacle}
        <p class="note attention" role="status">
          {describeObstacle(sync.obstacle)}
          <a
            class="link"
            href={resolve("/(workspace)/sprints/[id]", { id: sprint.id })}
          >
            Open {sprint.name}
          </a>
        </p>
      {/if}
    {:else if sync.canStart && !sprint.syncTickets}
      <p class="note">
        The tickets of {sprint.name} aren't synced yet
        <button type="button" class="link" onclick={() => (starting = true)}>
          Sync its tickets
        </button>
      </p>
    {/if}
    {#if recap.outside + recap.unknown > 0}
      <div class="notes">
        {#if recap.outside > 0}
          <p class="note">
            <a class="quiet" href="{resolve('/settings/team')}#recap-people">
              {plural(recap.outside, "ticket")} of people who aren't here
            </a>
          </p>
        {/if}
        {#if recap.unknown > 0}
          <p class="note">
            todai doesn't know yet who has {recap.unknown} of the tickets
            {#if !sync.isNotionConnected}
              <a class="link" href={resolve("/settings/integrations")}>
                Connect Notion
              </a>
            {/if}
          </p>
        {/if}
      </div>
    {/if}
  </div>
  <div class="toolbar">
    <SegmentedControl
      label="Layout"
      options={LAYOUTS}
      value={layout}
      onPick={(value) => (recapView.layout = value)}
    />
    <FieldCheckbox
      label="Only in progress"
      color="pink"
      class="gap-x-2!"
      bind:checked={recapView.onlyInProgress}
    />
    {#if pinned && layout !== "grid"}
      <PinnedChantier
        chantier={pinned}
        people={(peopleOf.get(pinned.id) ?? []).map(
          ({ id, name }) => names.get(id) ?? name,
        )}
        onClear={() => focus.clear()}
      />
    {/if}
  </div>
  {#if layout === "grid"}
    <RecapGrid
      columns={recap.columns}
      chantiers={known}
      {onlyInProgress}
      {names}
    />
  {:else}
    <div class="board">
      {#each columns as { column, chantierCount } (column.person?.id)}
        <RecapColumn {column} {chantierCount} emptyText={emptyTextOf(column)}>
          {#if layout === "chantier"}
            <ChantierCards
              groups={chantierCards(column.tickets, known, onlyInProgress)}
              person={column.person}
              {peopleOf}
              {focus}
              {onOpen}
            />
          {:else}
            <StatusGroups
              tickets={column.tickets}
              chantiers={known}
              {onlyInProgress}
              {focus}
              {onOpen}
            />
          {/if}
        </RecapColumn>
      {/each}
    </div>
  {/if}
{/if}
{#if starting}
  <TicketSyncStartModal bind:show={starting} {scope} name={sprint.name} />
{/if}
{#if openTicketId}
  <TicketWindow id={openTicketId} onClose={() => (openTicketId = null)} />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .header {
    @apply flex shrink-0 flex-wrap items-start gap-x-4 gap-y-3 px-6;
  }

  .title {
    @apply text-xl font-semibold text-white;
  }

  .subtitle {
    @apply mt-1 text-sm text-slate-400;
  }

  .actions {
    @apply flex flex-wrap items-center gap-2;
  }

  /* As the menu of the sprints next to them */
  .actions :global(.quiet-button) {
    @apply h-9 items-center border-white/10! bg-white/5! not-focus-visible:outline-hidden hover:border-white/20!;
  }

  .state {
    @apply flex shrink-0 flex-col gap-1.5 px-6;
  }

  .notes {
    @apply flex flex-wrap gap-x-5 gap-y-1;
  }

  .toolbar {
    @apply flex shrink-0 flex-wrap items-center gap-3 px-6;
  }

  .note {
    @apply text-[13px]/5 text-slate-400;

    &.attention {
      @apply text-amber-300;
    }
  }

  .link {
    @apply ml-1 cursor-pointer font-medium text-pink-400 underline underline-offset-2 hover:text-pink-300;
  }

  .quiet {
    @apply rounded-sm underline decoration-white/20 underline-offset-3 hover:text-white hover:decoration-white/60;
  }

  /* Scrolls both ways, up to the sides of the page */
  .board {
    @apply flex min-h-0 flex-1 items-start gap-3 overflow-auto px-6 pb-6;
  }
</style>
