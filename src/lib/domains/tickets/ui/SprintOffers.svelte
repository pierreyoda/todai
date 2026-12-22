<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { ClassValue } from "svelte/elements";
import { dateToTodaiDate } from "#core/time";
import {
  nextSprint,
  type Sprint,
  sprintOffers,
  sprintsQueryOptions,
} from "#domains/planning";
import { sprintOffersQueryOptions } from "../api/queries";
import { offeredFor, withoutEnd } from "../model/sprintOffers";
import SprintTicketsOffer from "./SprintTicketsOffer.svelte";

/** Offers to move the tickets that are in another sprint in Notion, if any: a line for each of these sprints. */
type SprintOffersProps = {
  /** Only for this one, on its page. */
  sprint?: Sprint;
  /** The sprint whose `SprintEndOffer` is shown too: it counts what's left of it. */
  ended?: Sprint;
  class?: ClassValue;
};
const { sprint, ended, class: extraClass }: SprintOffersProps = $props();

const sprints = createQuery(() => sprintsQueryOptions);
const offers = createQuery(() => sprintOffersQueryOptions);
const end = $derived.by(() => {
  if (!ended || sprintOffers.isDeclined(ended.id)) return undefined;
  const today = dateToTodaiDate(new Date());
  const next = nextSprint(sprints.data ?? [], ended, today);
  return next && { from: ended.id, to: next.id };
});
/** The sprint that the end's offer already tells of. */
const toldId = $derived(
  offeredFor(offers.data ?? [], end?.to).some(
    ({ sprintId }) => sprintId === end?.from,
  )
    ? end?.to
    : undefined,
);
const shown = $derived(
  withoutEnd(offers.data ?? [], end).flatMap(({ sprintId, tickets }) => {
    const to = sprints.data?.find(({ id }) => id === sprintId);
    return to && (!sprint || sprint.id === to.id) ? [{ to, tickets }] : [];
  }),
);
</script>

{#each shown as { to, tickets } (to.id)}
  <SprintTicketsOffer
    sprint={to}
    {tickets}
    sprints={sprints.data ?? []}
    isOnItsPage={!!sprint}
    isOthers={to.id === toldId}
    class={extraClass}
  />
{/each}
