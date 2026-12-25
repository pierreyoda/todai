<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { ClassValue } from "svelte/elements";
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
import Banner from "#shared/ui/organisms/Banner.svelte";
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
  <Banner
    icon={IconArrowPath}
    title={`Sync the tickets of ${to.name} too`}
    detail={`${from.name} ${sprintState(from, today) === "ended" ? "ended" : "ends today"}`}
    label={`Tickets of ${to.name} in Notion`}
    class={extraClass}
  >
    {#snippet actions()}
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
    {/snippet}
  </Banner>
{/if}
{#if starting && picked}
  <TicketSyncStartModal
    bind:show={starting}
    scope={{ kind: "sprint", id: picked.id }}
    name={picked.name}
  />
{/if}
