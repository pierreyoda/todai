<script lang="ts">
import type { UUID } from "node:crypto";
import { tick, untrack } from "svelte";
import { dateToTodaiDate } from "#core/time";
import { shortNames, type TeamPerson } from "#domains/people";
import type { Chantier, Sprint } from "#domains/planning";
import {
  createTicketSync,
  describeObstacle,
  TicketSyncStartModal,
  TicketWindow,
} from "#domains/tickets";
import Button from "#shared/ui/atoms/Button.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import { hasOverlayOpen } from "#shared/ui/behaviors/overlays.ts";
import { reveal } from "#shared/ui/behaviors/reveal.ts";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import SegmentedControl from "#shared/ui/molecules/SegmentedControl.svelte";
import KanbanBoard from "#shared/ui/organisms/KanbanBoard.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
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
import { describeDays, plural } from "../model/words";
import { ChantierFocus } from "../state/chantierFocus.svelte";
import { recapView } from "../state/recapView.svelte";
import ChantierCards from "./ChantierCards.svelte";
import ConstellationPanel from "./ConstellationPanel.svelte";
import PinnedChantier from "./PinnedChantier.svelte";
import RecapColumn from "./RecapColumn.svelte";
import RecapGapState from "./RecapGapState.svelte";
import RecapGrid from "./RecapGrid.svelte";
import RecapTotal from "./RecapTotal.svelte";
import SprintMenu from "./SprintMenu.svelte";
import StatusGroups from "./StatusGroups.svelte";
import TeamViewHeader from "./TeamViewHeader.svelte";
import TeamViewPanel from "./TeamViewPanel.svelte";

/** Team View for a sprint, kept up to date with Notion: who works on what. */
type SprintRecapProps = {
  sprints: readonly Sprint[];
  sprint: Sprint;
  onPick: (id: UUID) => void;
  recap: Recap;
  people: readonly TeamPerson[];
  hasTeam: boolean;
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
  people,
  hasTeam,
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

// The constellation highlights them on its own
$effect(() => {
  const asked = recapView.personToShow;
  if (!asked || recapView.tab !== "recap") return;
  untrack(() => {
    recapView.personToShow = undefined;
    void showPerson(asked);
  });
});
const showPerson = async (id: string) => {
  await tick();
  const column = document.querySelector<HTMLElement>(
    `[data-person-id="${CSS.escape(id)}"]`,
  );
  if (column) await reveal(column, { large: true });
};

const onkeydown = (event: KeyboardEvent) => {
  if (event.key !== "Escape" || event.defaultPrevented) return;
  if (!focus.pinned || layout === "grid" || recapView.tab !== "recap") return;
  // It closes these first
  if (hasOverlayOpen()) return;
  focus.clear();
};
</script>

<svelte:window {onkeydown} />

<TeamViewHeader people={people.length}>
  <SprintMenu {sprints} {sprint} {onPick} />
  {#if sync.isOn && sync.isNotionConnected}
    <IconButton
      icon={IconArrowPath}
      variant="secondary"
      size="md"
      label="Refresh"
      hint={sync.checkedAt
        ? `Checked ${formatRelativeTime(sync.checkedAt).toLowerCase()}`
        : undefined}
      pending={sync.isRefreshing}
      onclick={sync.refresh}
    />
  {/if}
</TeamViewHeader>

{#if recapView.tab === "constellation"}
  <ConstellationPanel {people} {chantiers} {sprint} {hasTeam} />
{:else}
<TeamViewPanel tab="recap">

{#if gap}
  <RecapGapState
    {gap}
    {sprint}
    database={database?.title ?? ""}
    onSync={() => (starting = true)}
  />
{:else}
  <Stack>
    <RecapTotal total={recap.total} days={describeDays(sprint, today)} />
    {#if sync.isOn && sync.isNotionConnected}
      {#if sync.problem && !sync.isRefreshing}
        <InlineMessage tone="warning" variant="plain">
          {sync.problem.text}
          {#if sync.checkedAt}
            · last checked {formatRelativeTime(sync.checkedAt).toLowerCase()}
          {/if}
          {#if sync.problem.fix === "integrations"}
            <Link href={resolve("/settings/integrations")}>Open Integrations</Link>
          {/if}
        </InlineMessage>
      {/if}
      {#if sync.obstacle}
        <InlineMessage tone="warning" variant="plain">
          {describeObstacle(sync.obstacle)}
          <Link href={resolve("/(workspace)/sprints/[id]", { id: sprint.id })}>
            Open {sprint.name}
          </Link>
        </InlineMessage>
      {/if}
    {:else if sync.canStart && !sprint.syncTickets}
      <Inline wrap>
        <Text level="muted">The tickets of {sprint.name} aren't synced yet</Text>
        <Button variant="secondary" size="xs" onclick={() => (starting = true)}>
          Sync its tickets
        </Button>
      </Inline>
    {/if}
    {#if recap.outside + recap.unknown > 0}
      <Inline gap="lg" wrap>
        {#if recap.outside > 0}
          <Text level="muted">
            <Link
              href="{resolve('/settings/team')}#people"
            >
              {plural(recap.outside, "ticket")} of people who aren't here
            </Link>
          </Text>
        {/if}
        {#if recap.unknown > 0}
          <Text level="muted">
            todai doesn't know yet who has {recap.unknown} of the tickets
            {#if !sync.isNotionConnected}
              <Link href={resolve("/settings/integrations")}>Connect Notion</Link>
            {/if}
          </Text>
        {/if}
      </Inline>
    {/if}
  </Stack>
  <Inline gap="md" wrap>
    <SegmentedControl
      label="Layout"
      options={LAYOUTS}
      value={layout}
      onPick={(value) => (recapView.layout = value)}
    />
    <FieldCheckbox
      label="Only in progress"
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
  </Inline>
  {#if layout === "grid"}
    <RecapGrid
      columns={recap.columns}
      chantiers={known}
      {onlyInProgress}
      {names}
    />
  {:else}
    <!-- Up to the sides of the page -->
    <KanbanBoard
      label="Tickets by person"
      columns="fixed"
      padding="lg"
      class="-mx-4 -mb-4"
    >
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
    </KanbanBoard>
  {/if}
{/if}
</TeamViewPanel>
{/if}
{#if starting}
  <TicketSyncStartModal bind:show={starting} {scope} name={sprint.name} />
{/if}
{#if openTicketId}
  <TicketWindow id={openTicketId} onClose={() => (openTicketId = null)} />
{/if}
