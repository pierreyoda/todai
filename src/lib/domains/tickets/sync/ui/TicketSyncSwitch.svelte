<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { ClassValue } from "svelte/elements";
import { needsUser } from "#core/integrations";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import Button from "#shared/ui/Button.svelte";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import Switch from "#shared/ui/Switch.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
import { resolve } from "$app/paths";
import { describeProblem } from "../../links/model/statuses";
import {
  createRefreshTicketsMutation,
  createRestoreSyncedTicketsMutation,
} from "../api/mutations";
import {
  ticketSyncQueryOptions,
  ticketsRefreshQueryOptions,
} from "../api/queries";
import {
  countTickets,
  describeContinued,
  describeLeft,
  describeObstacle,
  describeUnavailable,
  SPRINT_OVER,
} from "../model/messages";
import type { SyncedGroup, SyncScope } from "../model/types";
import { ticketDepartures } from "../state/departures.svelte";
import TicketSetupModal from "./TicketSetupModal.svelte";
import TicketSyncStartModal from "./TicketSyncStartModal.svelte";
import TicketSyncStopModal from "./TicketSyncStopModal.svelte";

/**
 * Syncs the tickets of a chantier or of a sprint with Notion, if it's linked to its page: starts and stops it, keeps them
 * up to date while it's shown, and tells where this stands.
 */
type TicketSyncSwitchProps = {
  kind: SyncScope["kind"];
  /** The chantier, or the sprint. */
  group: SyncedGroup;
  class?: ClassValue;
};
const { kind, group, class: extraClass }: TicketSyncSwitchProps = $props();

const scope = $derived({ kind, id: group.id });

const workspace = createQuery(() => activeWorkspaceQueryOptions);
const isNotionConnected = $derived(isConnected(workspace.data, "notion"));
const sync = createQuery(() => ({
  ...ticketSyncQueryOptions(scope),
  enabled: !!group.notion,
}));
const isOn = $derived(!!group.notion && !!sync.data?.isOn);
/** Without a connection, only a teammate can have started it. */
const canStart = $derived(isNotionConnected && !!group.notion?.isAvailable);
const refresh = createQuery(() => ({
  ...ticketsRefreshQueryOptions(scope),
  enabled: isOn && isNotionConnected,
}));
const refreshNow = createRefreshTicketsMutation(() => scope);
const restore = createRestoreSyncedTicketsMutation(() => scope);

const isRefreshing = $derived(refresh.isFetching || refreshNow.isPending);
const checkedAt = $derived(sync.data?.checkedAt);
const obstacle = $derived(refresh.data?.obstacle);
const problem = $derived.by(() => {
  const error = refreshNow.error ?? refresh.error;
  if (error) return { text: String(error), fix: "retry" as const };
  const found = refresh.data?.problem;
  return (
    found && {
      text: describeProblem("notion", found).label,
      fix: needsUser(found) ? ("integrations" as const) : ("retry" as const),
    }
  );
});
const left = $derived(describeLeft(ticketDepartures.of(group.id), kind));

let starting = $state(false);
let stopping = $state(false);
let settingUp = $state(false);
</script>

{#if group.notion && sync.data && (isOn || canStart)}
  <section class={["sync", extraClass]} aria-label="Tickets from Notion">
    <div class="line">
      <Switch
        label="Sync the tickets from Notion"
        checked={isOn}
        onToggle={(on) => {
          if (on) starting = true;
          else stopping = true;
        }}
      />
      <p class="state" role="status">
        {#if !isOn}
          All its tickets in Notion, kept up to date
        {:else if !isNotionConnected}
          Connect Notion to keep them up to date
        {:else if isRefreshing}
          Checking…
        {:else if problem}
          <span class="text-amber-300">{problem.text}</span>
          {#if checkedAt}
            · last checked {formatRelativeTime(checkedAt).toLowerCase()}
          {/if}
        {:else if sync.data.isOver}
          {SPRINT_OVER}
        {:else if checkedAt}
          Checked {formatRelativeTime(checkedAt).toLowerCase()}
        {/if}
      </p>
      {#if isOn}
        {#if !isNotionConnected || (problem?.fix === "integrations" && !isRefreshing)}
          <a class="action" href={resolve("/settings/integrations")}>
            Open Integrations
          </a>
        {:else}
          <Button
            style="plain"
            size="sm"
            disabled={isRefreshing}
            onclick={() => refreshNow.mutate()}
          >
            <IconArrowPath
              class={["self-center", isRefreshing && "motion-safe:animate-spin"]}
            />
            {problem && !isRefreshing ? "Try again" : "Refresh"}
          </Button>
        {/if}
      {/if}
    </div>
    {#if isOn}
      {#if obstacle}
        <div class="line message attention" role="alert">
          <p class="text">{describeObstacle(obstacle)}</p>
          {#if obstacle.kind === "missingColumns"}
            <Button color="zinc" size="sm" onclick={() => (settingUp = true)}>
              Choose
            </Button>
          {/if}
        </div>
      {/if}
      {#if left}
        <div class="line message">
          <p class="text">{left}</p>
          <Button
            style="plain"
            size="sm"
            onclick={() => ticketDepartures.close(group.id)}
          >
            Got it
          </Button>
        </div>
      {/if}
      {#if sync.data.continued > 0}
        <p class="line message text">
          {describeContinued(sync.data.continued)}
        </p>
      {/if}
      {#if sync.data.unavailable > 0}
        <p class="line message text">
          {describeUnavailable(sync.data.unavailable)}
        </p>
      {/if}
      {#each sync.data.elsewhere as { chantierId, name, count } (chantierId)}
        <p class="line message text">
          <span>
            {countTickets(count)}
            {count === 1 ? "is" : "are"} in another chantier:
            <a
              class="link"
              href={resolve("/(workspace)/chantiers/[id]", { id: chantierId })}
            >{name}</a>
          </span>
        </p>
      {/each}
      {#if sync.data.deleted > 0}
        <div class="line message">
          <p class="text">
            You deleted {countTickets(sync.data.deleted)} of this {kind}
          </p>
          <Button
            style="plain"
            size="sm"
            disabled={restore.isPending}
            onclick={() => restore.mutate()}
          >
            Restore
          </Button>
        </div>
      {/if}
    {/if}
  </section>
{/if}
{#if starting}
  <TicketSyncStartModal bind:show={starting} {scope} name={group.name} />
{/if}
{#if stopping}
  <TicketSyncStopModal bind:show={stopping} {scope} />
{/if}
{#if settingUp}
  <TicketSetupModal bind:show={settingUp} />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .sync {
    @apply shrink-0 divide-y divide-white/5 rounded-lg bg-white/3 text-sm/5 text-slate-400 ring-1 ring-white/10;
  }

  /* As tall with or without a button */
  .line {
    @apply flex min-h-10 items-center gap-3 py-1 pr-1.5 pl-3.5;
  }

  .state,
  .text {
    @apply min-w-0 flex-1;
  }

  .message {
    @apply min-h-9 text-slate-300;

    &.attention {
      @apply text-amber-300;
    }
  }

  .action {
    @apply rounded-md px-2.5 py-1 font-medium text-white hover:bg-white/10;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .link {
    @apply font-medium text-pink-400 underline underline-offset-2 hover:text-pink-300;
  }
</style>
