<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { ClassValue } from "svelte/elements";
import { slide } from "svelte/transition";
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
</script>

{#if offered && incomplete.length > 0}
  <aside
    class={["offer", extraClass]}
    aria-label={`What's left of ${sprint.name}`}
    transition:slide={{ duration: 200 }}
  >
    <div class="line">
      <span class="icon"><IconFlag /></span>
      <p class="text">
        <span class="title">
          {incomplete.length} incomplete {incomplete.length === 1 ? "ticket" : "tickets"}{sprint.syncTickets ? " of yours" : ""}
        </span>
        <span class="detail">
          left in {sprint.name}, which ended{#if !next && withDay > 0}{" · "}{withDay === incomplete.length ? "they keep" : `${withDay} of them ${withDay === 1 ? "keeps" : "keep"}`}
            their day{/if}{#if inNext.length > 0}{" · "}{inNext.length === incomplete.length ? (inNext.length === 1 ? "it is" : "they are") : `${inNext.length} of them ${inNext.length === 1 ? "is" : "are"}`}
            in {next?.name} in Notion{/if}
        </span>
      </p>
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
    </div>
    {#if moveTickets.isError}
      <p class="error" role="alert">
        Could not move them: {String(moveTickets.error)}
      </p>
    {:else if refuse.isError}
      <p class="error" role="alert">
        Could not leave them: {String(refuse.error)}
      </p>
    {/if}
  </aside>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  /* As the banner of the unfinished tickets of the last days */
  .offer {
    @apply flex shrink-0 flex-col rounded-xl bg-white/3 ring-1 ring-white/10;
  }

  .line {
    @apply flex items-center gap-2 px-3.5 py-2.5;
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

  .error {
    @apply px-3.5 pb-2.5 text-sm text-red-400;
  }
</style>
