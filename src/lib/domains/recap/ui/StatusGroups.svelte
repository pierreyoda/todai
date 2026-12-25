<script lang="ts">
import { groupBy } from "#shared/utils/groupBy.ts";
import { type ChantiersById, chantierOf } from "../model/chantiers";
import type { RecapStatus, RecapTicket } from "../model/types";
import type { ChantierFocus } from "../state/chantierFocus.svelte";
import StatusGroup from "./StatusGroup.svelte";

/** What someone does, by how far it is. */
type StatusGroupsProps = {
  tickets: readonly RecapTicket[];
  chantiers: ChantiersById;
  onlyInProgress: boolean;
  focus: ChantierFocus;
  onOpen: (id: RecapTicket["id"]) => void;
};
const { tickets, chantiers, onlyInProgress, focus, onOpen }: StatusGroupsProps =
  $props();

const STATUSES: readonly RecapStatus[] = ["inProgress", "toDo", "done"];

const byStatus = $derived(groupBy(tickets, ({ status }) => status));
const statuses = $derived.by(() => {
  if (onlyInProgress) return STATUSES.slice(0, 1);
  // Unusual: only told if there are some
  return byStatus.has("cancelled")
    ? [...STATUSES, "cancelled" as const]
    : STATUSES;
});
</script>

{#each statuses as status (status)}
  <StatusGroup
    {status}
    tickets={byStatus.get(status) ?? []}
    chantierOf={(ticket) => chantierOf(ticket, chantiers)}
    {focus}
    {onOpen}
  />
{/each}
