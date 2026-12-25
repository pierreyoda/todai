<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { teamQueryOptions } from "#domains/team";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ButtonGroup from "#shared/ui/molecules/ButtonGroup.svelte";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import List from "#shared/ui/organisms/List.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { createStartTicketSyncMutation } from "../api/mutations";
import { readyTicketsQueryOptions } from "../api/queries";
import {
  anyOf,
  countTickets,
  describeAdded,
  describeMoving,
  describeTeamsLeft,
} from "../model/messages";
import { describeTeams } from "../model/teams";
import type {
  NotionTickets,
  PickedTicket,
  SprintTeams,
  SyncScope,
} from "../model/types";
import LinkedTicketsPicker from "./LinkedTicketsPicker.svelte";

/** Reads the tickets of a chantier or of a sprint in Notion, then lets the user confirm that they're synced. */
type TicketSyncStartProps = {
  scope: SyncScope;
  /** The one of the chantier, or of the sprint. */
  name: string;
  setup: NotionTickets;
  /** For a sprint, the teams whose tickets it has: `null` for all of them. */
  teams?: SprintTeams | null;
  /** Whether it's a sprint whose tickets are already synced: only its teams change then. */
  isSynced?: boolean;
  /** To pick other teams, for a sprint. */
  onBack?: () => void;
  /** To change the database, or its columns. */
  onChange: () => void;
  onDone: () => void;
  onCancel: () => void;
};
const {
  scope,
  name,
  setup,
  teams = null,
  isSynced = false,
  onBack,
  onChange,
  onDone,
  onCancel,
}: TicketSyncStartProps = $props();

const isSprint = $derived(scope.kind === "sprint");
/** How many tickets were read so far. */
let read = $state(0);
const ready = createQuery(() =>
  readyTicketsQueryOptions(scope, setup, teams, (count) => (read = count)),
);
const team = createQuery(() => teamQueryOptions);
/** The regular tickets that become synced: none unless the user picks them. */
let picked = $state.raw<readonly PickedTicket[]>([]);
const start = createStartTicketSyncMutation(() => scope, {
  onSuccess: () => onDone(),
});

const readAgain = () => {
  start.reset();
  picked = [];
  void ready.refetch();
};
</script>

<Card padding="md" class="shrink-0">
  <Inline gap="md">
    <Text truncate class="flex-1">
      <Text as="span" level="strong" weight="medium">
        {setup.title || "Untitled"}
      </Text>
      <Text as="span" level="muted">
        · finished when {setup.statusColumn.name} is
        {anyOf(setup.finishedOptions)}
      </Text>
    </Text>
    <Button variant="secondary" size="sm" disabled={start.isPending} onclick={onChange}>
      Change…
    </Button>
  </Inline>
</Card>
{#if teams}
  <Text>
    <Text as="span" level="muted">Teams:</Text>
    {describeTeams(teams)}
  </Text>
{/if}
{#if ready.data && !ready.isFetching}
  {@const {
    count,
    finished,
    mine,
    elsewhere,
    moving,
    newChantiers,
    deleted,
    left,
    linked,
  } = ready.data}
  {@const leaving = describeTeamsLeft(left)}
  <Stack gap="md" class="min-h-0 flex-1">
    <Stack>
      <Text size="control" level="strong" weight="semibold">
        {countTickets(count)} in Notion{#if finished > 0}, {finished === count
            ? "all"
            : finished} finished{/if}{#if isSprint && count > 0}, {mine === 0
            ? "none"
            : mine} yours{/if}
      </Text>
      <Text level="muted">
        {#if isSynced}
          {name} only has {count === 0 ? "the new ones" : "these ones"} then,
          kept up to date with Notion.
        {:else}
          {count === 0 ? "New ones are" : "They're"} added to {name}, and kept up
          to date with Notion.
        {/if}
        todai changes nothing in Notion, unless you confirm a bulk edit.
      </Text>
    </Stack>
    {#if newChantiers.length > 0}
      <Collapse class="-mx-2 shrink-0">
        {#snippet heading()}
          {describeAdded(newChantiers.length)}
        {/snippet}
        <!-- Scrolls on its own: a sprint can add a hundred of them -->
        <ScrollArea contained fade label="New chantiers" class="ml-8 max-h-36">
          <List items={newChantiers.map((title, id) => ({ id, title }))}>
            {#snippet item({ title })}
              <li>
                <Text level="muted" truncate {title}>{title || "Untitled"}</Text>
              </li>
            {/snippet}
          </List>
        </ScrollArea>
      </Collapse>
    {/if}
    {#if leaving}
      <Text level="muted">{leaving}.</Text>
    {/if}
    {#if moving > 0}
      <Text level="muted">{describeMoving(moving)}.</Text>
    {/if}
    {#if elsewhere > 0}
      <Text level="muted">
        {countTickets(elsewhere)}
        {elsewhere === 1 ? "is" : "are"} already in another synced chantier, and
        {elsewhere === 1 ? "stays" : "stay"} there.
      </Text>
    {/if}
    {#if deleted > 0}
      <Text level="muted">
        {countTickets(deleted)} you deleted {deleted === 1 ? "stays" : "stay"}
        deleted. You can restore {deleted === 1 ? "it" : "them"} afterwards.
      </Text>
    {/if}
    {#if linked.length > 0}
      <LinkedTicketsPicker {linked} {scope} bind:picked />
    {/if}
  </Stack>
  {#if team.data && count > 0}
    <Text level="muted">
      Your next push shares {count === 1
        ? "the title of this ticket"
        : `the titles of these ${count} tickets`}
      {#if newChantiers.length > 0}
        and the names of these chantiers
      {/if}
      with {team.data.name}{#if isSprint}: {count + newChantiers.length}
        {count + newChantiers.length === 1 ? "file" : "files"} in its folder{/if}.
    </Text>
  {/if}
  {#if start.isError}
    <ErrorBanner
      title={isSynced
        ? "Could not change the teams"
        : "Could not start the synchronization"}
      error={start.error}
      action={{ label: "Read them again", onClick: readAgain }}
    />
  {/if}
{:else if ready.isFetching}
  <LoadingState
    size="sm"
    label={read > 0
      ? `${countTickets(read)} read from Notion…`
      : "Reading its tickets from Notion…"}
    class="m-auto"
  />
{:else if ready.isError}
  <ErrorBanner
    title="Could not read the tickets from Notion"
    error={ready.error}
    action={{ label: "Try again", onClick: () => void ready.refetch() }}
    class="m-auto max-w-md"
  />
{/if}
<ButtonGroup align="end" class="shrink-0">
  {#if onBack}
    <Button
      variant="ghost"
      class="mr-auto"
      disabled={start.isPending}
      onclick={onBack}
    >
      Back to the teams
    </Button>
  {/if}
  <Button variant="ghost" disabled={start.isPending} onclick={onCancel}>
    Cancel
  </Button>
  <Button
    disabled={!ready.data || ready.isFetching || start.isError}
    pending={start.isPending}
    onclick={() => start.mutate(picked)}
  >
    {isSynced ? "Sync these teams" : "Start syncing"}
  </Button>
</ButtonGroup>
