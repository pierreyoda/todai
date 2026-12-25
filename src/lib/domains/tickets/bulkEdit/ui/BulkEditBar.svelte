<script lang="ts">
import { cubicOut } from "svelte/easing";
import { prefersReducedMotion } from "svelte/motion";
import { fly } from "svelte/transition";
import { formatWeek } from "#core/time";
import type { Sprint } from "#domains/planning";
import Button from "#shared/ui/atoms/Button.svelte";
import IconXMark from "#shared/ui/icons/IconXMark.svelte";
import type { NotionOption } from "../../links/model/types";
import { MAX_CHANGES, type SprintChoice } from "../model/changes";
import type { BulkEdit } from "../model/types";
import ChoiceRow from "./ChoiceRow.svelte";

/** Floats over the bottom of a list while some of its tickets are selected: picks what to change them to. */
type BulkEditBarProps = {
  /** How many tickets are selected. */
  count: number;
  edit: BulkEdit;
  /** Those that the tickets can be put in, in a row of their own: none if it's empty. */
  sprints: readonly SprintChoice[];
  /** The room that it has, in pixels. */
  width: number;
  /** Why the changes couldn't be shown, if so. */
  problem: string | null;
  /** Without what stays. A `null` sprint is for none. */
  onReview: (picked: { option?: NotionOption; sprint?: Sprint | null }) => void;
  /** Picks the options, without any yet. */
  onConfigure: () => void;
  onClear: () => void;
};
const {
  count,
  edit,
  sprints,
  width,
  problem,
  onReview,
  onConfigure,
  onClear,
}: BulkEditBarProps = $props();

const NO_SPRINT = "none";

let optionId = $state<NotionOption["id"] | null>(null);
let sprintKey = $state<Sprint["id"] | typeof NO_SPRINT | null>(null);
/** Not one that the settings don't have anymore. */
const option = $derived(edit.options.find(({ id }) => id === optionId));
const hasSprints = $derived(sprints.length > 0);
/** `undefined` to keep theirs. */
const sprint = $derived(
  hasSprints && sprintKey === NO_SPRINT
    ? null
    : sprints.find(({ sprint }) => sprint.id === sprintKey)?.sprint,
);
const isTooMany = $derived(count > MAX_CHANGES);
const canReview = $derived(option !== undefined || sprint !== undefined);
/** What's left by the other parts of the bar: next to its only row, or on the side of both. */
const room = $derived(width - (hasSprints ? 250 : 340) - (isTooMany ? 90 : 0));

const sprintItems = $derived([
  ...sprints.map(({ sprint: { id, name, startDay, endDay }, mark }) => ({
    key: id,
    name,
    mark,
    detail: formatWeek({ start: startDay, end: endDay }),
  })),
  { key: NO_SPRINT, name: "None" } as const,
]);
</script>

<div
  class={["bar", hasSprints && "stacked"]}
  role="group"
  aria-label="With the selected tickets"
  transition:fly={{
    y: 24,
    duration: prefersReducedMotion.current ? 0 : 180,
    easing: cubicOut,
  }}
>
  <span class="count">
    <span role="status">{count} selected</span>
    {#if isTooMany}
      <span class="limit" role="alert">{MAX_CHANGES} at most</span>
    {/if}
  </span>
  <div class="rows">
    {#if edit.options.length === 0}
      <Button
        variant="secondary"
        size="sm"
        class="self-start"
        onclick={onConfigure}
      >
        Choose the statuses…
      </Button>
    {:else}
      <ChoiceRow
        label={edit.column.name}
        items={edit.options.map(({ id, ...it }) => ({ key: id, ...it }))}
        bind:picked={optionId}
        {room}
      />
    {/if}
    {#if hasSprints}
      <ChoiceRow
        label="Sprint"
        items={sprintItems}
        bind:picked={sprintKey}
        {room}
      />
    {/if}
    {#if problem}
      <span class="limit" role="alert">{problem}</span>
    {/if}
  </div>
  {#if edit.options.length > 0 || hasSprints}
    <Button
      size="sm"
      class="review shrink-0"
      disabled={!canReview || isTooMany}
      onclick={() => onReview({ option, sprint })}
    >
      Review…
    </Button>
  {/if}
  <Button
    variant="ghost"
    size="sm"
    class="clear shrink-0"
    aria-label="Clear the selection"
    title="Clear the selection (Esc)"
    onclick={onClear}
  >
    <IconXMark class="self-center" />
  </Button>
</div>

<style lang="postcss">
  @reference "tailwindcss";

  /* Centered with its margins rather than a transform, which its transition sets */
  .bar {
    @apply absolute inset-x-3 bottom-4 z-10 mx-auto flex w-max max-w-[calc(100%-1.5rem)] items-center gap-3;
    @apply rounded-xl border border-slate-500 bg-slate-700 py-2 pr-2 pl-4 shadow-xl shadow-slate-950/50;

    /* The rows, then on their side what's about both */
    &.stacked {
      @apply grid items-center gap-x-1 gap-y-2 py-2.5 pr-2.5;
      grid-template: "rows count clear" "rows review review" / minmax(0, auto) auto auto;
    }
  }

  .count {
    @apply flex shrink-0 gap-3 text-sm/6 font-medium text-white tabular-nums;
  }

  .rows {
    @apply flex min-w-0 flex-col gap-2;
  }

  .stacked {
    > .count {
      @apply gap-2;
      grid-area: count;
    }

    > .rows {
      @apply mr-2 self-stretch justify-center border-r border-slate-500 pr-3;
      --label-width: 2.75rem;
      grid-area: rows;
    }

    > :global(.review) {
      grid-area: review;
    }

    > :global(.clear) {
      grid-area: clear;
    }
  }

  .limit {
    @apply text-sm/6 font-normal text-amber-300;
  }
</style>
