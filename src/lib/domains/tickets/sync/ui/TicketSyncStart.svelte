<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { teamQueryOptions } from "#domains/team";
import Button from "#shared/ui/atoms/Button.svelte";
import IconSpinner from "#shared/ui/icons/IconSpinner.svelte";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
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

<div class="database">
  <p class="min-w-0 flex-1 truncate">
    <span class="font-medium text-white">{setup.title || "Untitled"}</span>
    <span class="text-slate-400">
      · finished when {setup.statusColumn.name} is
      {anyOf(setup.finishedOptions)}
    </span>
  </p>
  <Button variant="secondary" size="sm" disabled={start.isPending} onclick={onChange}>
    Change…
  </Button>
</div>
{#if teams}
  <p class="teams">
    <span class="text-slate-400">Teams:</span>
    {describeTeams(teams)}
  </p>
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
  <div class="content">
    <div>
      <p class="count">
        {countTickets(count)} in Notion{#if finished > 0}, {finished === count
            ? "all"
            : finished} finished{/if}{#if isSprint && count > 0}, {mine === 0
            ? "none"
            : mine} yours{/if}
      </p>
      <p class="hint">
        {#if isSynced}
          {name} only has {count === 0 ? "the new ones" : "these ones"} then,
          kept up to date with Notion.
        {:else}
          {count === 0 ? "New ones are" : "They're"} added to {name}, and kept up
          to date with Notion.
        {/if}
        todai changes nothing in Notion, unless you confirm a bulk edit.
      </p>
    </div>
    {#if newChantiers.length > 0}
      <div class="chantiers">
        <Collapse>
          {#snippet summary()}
            {describeAdded(newChantiers.length)}
          {/snippet}
          <ul class="names">
            {#each newChantiers as chantier, index (index)}
              <li class="truncate">{chantier || "Untitled"}</li>
            {/each}
          </ul>
        </Collapse>
      </div>
    {/if}
    {#if leaving}
      <p class="hint">{leaving}.</p>
    {/if}
    {#if moving > 0}
      <p class="hint">{describeMoving(moving)}.</p>
    {/if}
    {#if elsewhere > 0}
      <p class="hint">
        {countTickets(elsewhere)}
        {elsewhere === 1 ? "is" : "are"} already in another synced chantier, and
        {elsewhere === 1 ? "stays" : "stay"} there.
      </p>
    {/if}
    {#if deleted > 0}
      <p class="hint">
        {countTickets(deleted)} you deleted {deleted === 1 ? "stays" : "stay"}
        deleted. You can restore {deleted === 1 ? "it" : "them"} afterwards.
      </p>
    {/if}
    {#if linked.length > 0}
      <LinkedTicketsPicker {linked} {scope} bind:picked />
    {/if}
  </div>
  {#if team.data && count > 0}
    <p class="hint mt-3">
      Your next push shares {count === 1
        ? "the title of this ticket"
        : `the titles of these ${count} tickets`}
      {#if newChantiers.length > 0}
        and the names of these chantiers
      {/if}
      with {team.data.name}{#if isSprint}: {count + newChantiers.length}
        {count + newChantiers.length === 1 ? "file" : "files"} in its folder{/if}.
    </p>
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
{:else}
  <div class="waiting">
    {#if ready.isFetching}
      <IconSpinner class="size-5 animate-spin" />
      <p role="status">
        {read > 0
          ? `${countTickets(read)} read from Notion…`
          : "Reading its tickets from Notion…"}
      </p>
    {:else if ready.isError}
      <ErrorBanner
        title="Could not read the tickets from Notion"
        error={ready.error}
      />
      <Button variant="secondary" onclick={() => ready.refetch()}>Try again</Button>
    {/if}
  </div>
{/if}
<footer class="footer">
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
    disabled={!ready.data || ready.isFetching || start.isPending || start.isError}
    onclick={() => start.mutate(picked)}
  >
    {#if isSynced}
      {start.isPending ? "Saving…" : "Sync these teams"}
    {:else}
      {start.isPending ? "Starting…" : "Start syncing"}
    {/if}
  </Button>
</footer>

<style lang="postcss">
  @reference "tailwindcss";

  .database {
    @apply mb-4 flex shrink-0 items-center gap-3 rounded-lg bg-white/3 px-3 py-2 ring-1 ring-white/10;
  }

  .teams {
    @apply mb-4 text-slate-300;
  }

  .content {
    @apply flex min-h-0 flex-1 flex-col gap-4;
  }

  .count {
    @apply text-base/6 font-semibold text-white;
  }

  .hint {
    @apply text-[13px]/5 text-slate-400;
  }

  .chantiers {
    @apply -ml-2 text-[13px]/5 text-slate-300;
  }

  /* Scrolls on its own: a sprint can add a hundred of them */
  .names {
    @apply max-h-36 overflow-y-auto py-1 pl-8 text-slate-400;
  }

  .waiting {
    @apply m-auto flex max-w-md flex-col items-center gap-3 text-center text-slate-400;
  }

  .footer {
    @apply flex shrink-0 items-center justify-end gap-3 pt-4;
  }
</style>
