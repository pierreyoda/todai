<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { ClassValue } from "svelte/elements";
import { slide } from "svelte/transition";
import { dateToTodaiDate } from "#core/time";
import {
  nextToSync,
  type Sprint,
  sprintState,
  sprintSyncOffers,
  sprintsQueryOptions,
} from "#domains/planning";
import { activeWorkspaceQueryOptions, isConnected } from "#domains/workspaces";
import Button from "#shared/ui/atoms/Button.svelte";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import TicketSyncStartModal from "./TicketSyncStartModal.svelte";

/** Offers to sync the tickets of the next sprint too, from the last day of a synced one. */
type NextSprintSyncProps = {
  /** Only if it's one of these two, on its page. */
  sprint?: Sprint;
  class?: ClassValue;
};
const { sprint, class: extraClass }: NextSprintSyncProps = $props();

const workspace = createQuery(() => activeWorkspaceQueryOptions);
const sprints = createQuery(() => sprintsQueryOptions);
const today = $derived(dateToTodaiDate(new Date()));
const offered = $derived.by(() => {
  if (!isConnected(workspace.data, "notion")) return undefined;
  const found = nextToSync(sprints.data ?? [], today);
  if (!found || sprintSyncOffers.isDeclined(found.to.id)) return undefined;
  const isShown =
    !sprint || sprint.id === found.from.id || sprint.id === found.to.id;
  return isShown ? found : undefined;
});

/** The one whose tickets are about to be synced: kept while the window closes, as it's not offered anymore then. */
let picked = $state.raw<Sprint>();
let starting = $state(false);
</script>

{#if offered}
  {@const { from, to } = offered}
  <aside
    class={["offer", extraClass]}
    aria-label={`Tickets of ${to.name} in Notion`}
    transition:slide={{ duration: 200 }}
  >
    <span class="icon"><IconArrowPath /></span>
    <p class="text">
      <span class="title">Sync the tickets of {to.name} too</span>
      <span class="detail">
        {from.name}
        {sprintState(from, today) === "ended" ? "ended" : "ends today"}
      </span>
    </p>
    <Button
      variant="ghost"
      size="sm"
      onclick={() => sprintSyncOffers.decline(to.id)}
    >
      Not now
    </Button>
    <Button
      variant="secondary"
      size="sm"
      onclick={() => {
        picked = to;
        starting = true;
      }}
    >
      Sync them
    </Button>
  </aside>
{/if}
{#if starting && picked}
  <TicketSyncStartModal
    bind:show={starting}
    scope={{ kind: "sprint", id: picked.id }}
    name={picked.name}
  />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  /* As the offer at the end of a sprint */
  .offer {
    @apply flex shrink-0 items-center gap-2 rounded-xl bg-white/3 px-3.5 py-2.5 ring-1 ring-white/10;
  }

  .icon {
    @apply mr-1 grid size-8 shrink-0 place-items-center rounded-full bg-pink-400/12 text-pink-400;

    > :global(svg) {
      @apply size-4;
    }
  }

  .text {
    @apply flex min-w-0 flex-1 flex-wrap items-baseline gap-x-1.5 text-sm/5;
  }

  .title {
    @apply font-medium text-white;
  }

  .detail {
    @apply text-slate-400;
  }
</style>
