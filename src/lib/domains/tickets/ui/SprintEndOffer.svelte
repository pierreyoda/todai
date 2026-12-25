<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { ClassValue } from "svelte/elements";
import { dateToTodaiDate } from "#core/time";
import {
  nextSprint,
  type Sprint,
  sprintOffers,
  sprintState,
  sprintsQueryOptions,
} from "#domains/planning";
import Button from "#shared/ui/atoms/Button.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import Banner from "#shared/ui/organisms/Banner.svelte";
import {
  createAcceptSprintOfferMutation,
  createMoveTicketsToSprintMutation,
} from "../api/mutations";
import {
  leftTicketsQueryOptions,
  sprintOffersQueryOptions,
} from "../api/queries";
import { offeredFor } from "../model/sprintOffers";

/**
 * Once `sprint` ended, offers to move the tickets left incomplete in it to the next one, or to the backlog if there's
 * none: they stay in it until then, or for good if declined. Those that Notion already has in the next one can go there
 * alone. In a synced sprint, the tickets of other people aren't the user's to move.
 */
type SprintEndOfferProps = {
  sprint: Sprint;
  class?: ClassValue;
};
const { sprint, class: extraClass }: SprintEndOfferProps = $props();

const today = $derived(dateToTodaiDate(new Date()));
const offered = $derived(
  sprintState(sprint, today) === "ended" &&
    sprint.leftCount > 0 &&
    !sprintOffers.isDeclined(sprint.id),
);

const sprints = createQuery(() => sprintsQueryOptions);
const next = $derived(nextSprint(sprints.data ?? [], sprint, today));

const tickets = createQuery(() => ({
  ...leftTicketsQueryOptions(sprint.id),
  enabled: offered,
}));
const incomplete = $derived(tickets.data ?? []);
/** Without a sprint, they're only in the backlog if they have no day either. */
const withDay = $derived(incomplete.filter(({ day }) => day).length);

const notion = createQuery(() => ({
  ...sprintOffersQueryOptions,
  enabled: offered,
}));
const inNext = $derived(
  next
    ? offeredFor(notion.data ?? [], next.id).filter(
        ({ sprintId }) => sprintId === sprint.id,
      )
    : [],
);

const moveTickets = createMoveTicketsToSprintMutation(() => sprint);
const refuse = createAcceptSprintOfferMutation(() => next ?? sprint);
const isPending = $derived(moveTickets.isPending || refuse.isPending);

const leave = async () => {
  // Or they'd be offered again, as those of the next one in Notion
  if (inNext.length > 0)
    await refuse.mutateAsync({ moved: [], refused: inNext });
  sprintOffers.decline(sprint.id);
};
const problem = $derived.by(() => {
  if (moveTickets.isError)
    return `Could not move them: ${String(moveTickets.error)}`;
  return refuse.isError
    ? `Could not leave them: ${String(refuse.error)}`
    : undefined;
});
</script>

{#if offered && incomplete.length > 0}
  <Banner
    label={`What's left of ${sprint.name}`}
    icon={IconFlag}
    title={`${incomplete.length} incomplete ${incomplete.length === 1 ? "ticket" : "tickets"}${sprint.syncTickets ? " of yours" : ""}`}
    error={problem}
    class={extraClass}
  >
    {#snippet detail()}
      left in {sprint.name}, which ended{#if !next && withDay > 0}{" · "}{withDay === incomplete.length ? "they keep" : `${withDay} of them ${withDay === 1 ? "keeps" : "keep"}`}
        their day{/if}{#if inNext.length > 0}{" · "}{inNext.length === incomplete.length ? (inNext.length === 1 ? "it is" : "they are") : `${inNext.length} of them ${inNext.length === 1 ? "is" : "are"}`}
        in {next?.name} in Notion{/if}
    {/snippet}
    {#snippet actions()}
      <Button
        variant="ghost"
        size="sm"
        disabled={isPending}
        onclick={() => leave().catch(() => {})}
      >
        Leave them
      </Button>
      {#if next && inNext.length > 0 && inNext.length < incomplete.length}
        <Button
          variant="ghost"
          size="sm"
          disabled={isPending}
          onclick={() => moveTickets.mutate({ tickets: inNext, to: next })}
        >
          Move only {inNext.length === 1 ? "this one" : `these ${inNext.length}`}
        </Button>
      {/if}
      <Button
        variant="secondary"
        size="sm"
        disabled={isPending || sprints.isPending}
        onclick={() =>
          moveTickets.mutate({ tickets: incomplete, to: next ?? null })}
      >
        Move to {next?.name ?? "the backlog"}
      </Button>
    {/snippet}
  </Banner>
{/if}
