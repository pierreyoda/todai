<script lang="ts">
import type { ClassValue } from "svelte/elements";
import Button from "#shared/ui/atoms/Button.svelte";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import FieldSwitch from "#shared/ui/molecules/FieldSwitch.svelte";
import { formatRelativeTime } from "#shared/utils/timestamps.ts";
import { resolve } from "$app/paths";
import { createRestoreSyncedTicketsMutation } from "../api/mutations";
import {
  countTickets,
  describeContinued,
  describeLeft,
  describeObstacle,
  describeUnavailable,
  SPRINT_OVER,
} from "../model/messages";
import { describeTeams } from "../model/teams";
import type { SyncedGroup, SyncScope } from "../model/types";
import { ticketDepartures } from "../state/departures.svelte";
import { createTicketSync } from "../state/ticketSync.svelte";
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

const live = createTicketSync(
  () => scope,
  () => group,
);
const restore = createRestoreSyncedTicketsMutation(() => scope);

const left = $derived(describeLeft(ticketDepartures.of(group.id), kind));

let starting = $state(false);
let pickingTeams = $state(false);
let stopping = $state(false);
let settingUp = $state(false);
</script>

{#if group.notion && live.status && (live.isOn || live.canStart)}
  {@const sync = live.status}
  <section class={["sync", extraClass]} aria-label="Tickets from Notion">
    <div class="line">
      <FieldSwitch
        label="Sync the tickets from Notion"
        checked={live.isOn}
        onToggle={(on) => {
          if (on) starting = true;
          else stopping = true;
        }}
      />
      <p class="state" role="status">
        {#if !live.isOn}
          {kind === "sprint"
            ? "The tickets of the teams you pick, kept up to date"
            : "All its tickets in Notion, kept up to date"}
        {:else if !live.isNotionConnected}
          Connect Notion to keep them up to date
        {:else if live.isRefreshing}
          Checking…
        {:else if live.problem}
          <span class="text-amber-300">{live.problem.text}</span>
          {#if live.checkedAt}
            · last checked {formatRelativeTime(live.checkedAt).toLowerCase()}
          {/if}
        {:else if sync.isOver}
          {SPRINT_OVER}
        {:else if live.checkedAt}
          Checked {formatRelativeTime(live.checkedAt).toLowerCase()}
        {/if}
      </p>
      {#if live.isOn}
        {#if !live.isNotionConnected || (live.problem?.fix === "integrations" && !live.isRefreshing)}
          <a class="action" href={resolve("/settings/integrations")}>
            Open Integrations
          </a>
        {:else}
          <Button
            variant="ghost"
            size="sm"
            disabled={live.isRefreshing}
            onclick={live.refresh}
          >
            <IconArrowPath
              class={["self-center", live.isRefreshing && "motion-safe:animate-spin"]}
            />
            {live.problem && !live.isRefreshing ? "Try again" : "Refresh"}
          </Button>
        {/if}
      {/if}
    </div>
    {#if live.isOn}
      {#if kind === "sprint"}
        <div class="line message">
          <p class="text">{describeTeams(sync.teams)}</p>
          {#if live.isNotionConnected}
            <Button
              variant="ghost"
              size="sm"
              onclick={() => (pickingTeams = true)}
            >
              Teams…
            </Button>
          {/if}
        </div>
      {/if}
      {#if live.obstacle}
        <div class="line message attention" role="alert">
          <p class="text">{describeObstacle(live.obstacle)}</p>
          {#if live.obstacle.kind === "missingColumns"}
            <Button variant="secondary" size="sm" onclick={() => (settingUp = true)}>
              Choose
            </Button>
          {/if}
        </div>
      {/if}
      {#if left}
        <div class="line message">
          <p class="text">{left}</p>
          <Button
            variant="ghost"
            size="sm"
            onclick={() => ticketDepartures.close(group.id)}
          >
            Got it
          </Button>
        </div>
      {/if}
      {#if sync.continued > 0}
        <p class="line message text">
          {describeContinued(sync.continued)}
        </p>
      {/if}
      {#if sync.unavailable > 0}
        <p class="line message text">
          {describeUnavailable(sync.unavailable)}
        </p>
      {/if}
      {#each sync.elsewhere as { chantierId, name, count } (chantierId)}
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
      {#if sync.deleted > 0}
        <div class="line message">
          <p class="text">
            You deleted {countTickets(sync.deleted)} of this {kind}
          </p>
          <Button
            variant="ghost"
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
{#if pickingTeams}
  <TicketSyncStartModal
    bind:show={pickingTeams}
    {scope}
    name={group.name}
    isSynced
  />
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
