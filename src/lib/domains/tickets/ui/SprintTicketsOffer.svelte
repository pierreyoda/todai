<script lang="ts">
import type { ClassValue } from "svelte/elements";
import type { Sprint } from "#domains/planning";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import { createAcceptSprintOfferMutation } from "../api/mutations";
import type { Ticket } from "../model/types";
import TicketsOffer from "./TicketsOffer.svelte";

/** Offers to move to `sprint` some `tickets` that are in it in Notion. */
type SprintTicketsOfferProps = {
  sprint: Sprint;
  tickets: readonly Ticket[];
  sprints: readonly Sprint[];
  /** Whether it's told on the page of the sprint. */
  isOnItsPage: boolean;
  /** Whether some others were just told, as left in the sprint that ended. */
  isOthers: boolean;
  class?: ClassValue;
};
const {
  sprint,
  tickets,
  sprints,
  isOnItsPage,
  isOthers,
  class: extraClass,
}: SprintTicketsOfferProps = $props();

const accept = createAcceptSprintOfferMutation(() => sprint);
const other = $derived(isOthers ? "other " : "");
const where = $derived(isOnItsPage ? "this sprint" : sprint.name);
</script>

<TicketsOffer
  {tickets}
  label={`Tickets of ${sprint.name} in Notion`}
  title={tickets.length === 1
    ? `1 ${other}ticket is in ${where} in Notion`
    : `${tickets.length} ${other}tickets are in ${where} in Notion`}
  detail={tickets.length === 1
    ? "it keeps its day and its chantier"
    : "they keep their day and their chantier"}
  verb="Move"
  verbAll="Move them"
  leftFor={where}
  placeOf={({ sprintId }) =>
    sprints.find(({ id }) => id === sprintId)?.name ?? "No sprint"}
  canLeave
  isPending={accept.isPending}
  error={accept.isError
    ? `Could not move them: ${String(accept.error)}`
    : undefined}
  onPicked={(moved, refused) => accept.mutateAsync({ moved, refused })}
  class={extraClass}
>
  {#snippet icon()}
    <IconFlag />
  {/snippet}
</TicketsOffer>
