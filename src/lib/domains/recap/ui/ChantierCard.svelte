<script lang="ts">
import { dateToTodaiDate } from "#core/time";
import { isLate, PlanningBar } from "#domains/planning";
import { MemberAvatar } from "#domains/team";
import { progressOf } from "../model/recap";
import type { ChantierGroup, RecapPerson, RecapTicket } from "../model/types";
import { formatDue } from "../model/words";
import type { ChantierFocus } from "../state/chantierFocus.svelte";
import CardTickets from "./CardTickets.svelte";

/** What someone does in a chantier, or without any. */
type ChantierCardProps = {
  group: ChantierGroup;
  /** Who else has tickets of the chantier in the sprint. */
  others: readonly RecapPerson[];
  focus: ChantierFocus;
  onOpen: (id: RecapTicket["id"]) => void;
};
const { group, others, focus, onOpen }: ChantierCardProps = $props();

/** As many as there's room for. */
const MAX_OTHERS = 6;

const { chantier, tickets, counts } = $derived(group);
const left = $derived(
  [
    counts.inProgress > 0 && `${counts.inProgress} in progress`,
    counts.toDo > 0 && `${counts.toDo} to do`,
  ].filter((words) => words !== false),
);
const today = $derived(dateToTodaiDate(new Date()));
const dueDay = $derived(
  chantier && isLate(chantier, today) ? chantier.notion?.page?.dueDay : null,
);
const shownOthers = $derived(
  others.length > MAX_OTHERS ? others.slice(0, MAX_OTHERS - 1) : others,
);
</script>

<!-- The pointer only shows more of what the button does -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<article
  class={[
    "card",
    !chantier && "none",
    chantier && focus.pinned === chantier.id && "pinned",
    focus.isFaded(chantier?.id ?? null) && "faded",
  ]}
  style:--color={chantier?.color ?? "var(--color-slate-400)"}
  onpointerenter={() => chantier && focus.hover(chantier.id)}
  onpointerleave={() => focus.hover(null)}
>
  {#if chantier}
    {@const { id, name } = chantier}
    <h3 class="title">
      <button
        type="button"
        class="pick"
        title={name}
        aria-pressed={focus.pinned === id}
        onclick={() => focus.toggle(id)}
      >
        <span class="color"></span>
        <span class="truncate">{name}</span>
      </button>
    </h3>
  {:else}
    <h3 class="title">No chantier</h3>
  {/if}
  <PlanningBar progress={progressOf(counts)} color="var(--color)" />
  <p class="words">
    {#each left as words, index (words)}
      {index > 0 ? " · " : ""}<span class={[index === 0 && "first"]}>{words}</span>
    {:else}
      <span class="first">Done</span>
    {/each}
    {#if dueDay}
      {" · "}<span class="late">Was due {formatDue(dueDay, today)}</span>
    {/if}
  </p>
  <CardTickets {tickets} {onOpen} />
  {#if others.length > 0}
    <div class="others">
      <span class="min-w-0 flex-1">Also on it</span>
      {#each shownOthers as person (person.id)}
        <MemberAvatar name={person.name} label={person.name} />
      {/each}
      {#if shownOthers.length < others.length}
        <span
          title={others.slice(shownOthers.length).map(({ name }) => name).join(", ")}
        >+{others.length - shownOthers.length}</span>
      {/if}
    </div>
  {/if}
</article>

<style lang="postcss">
  @reference "tailwindcss";

  .card {
    @apply relative flex flex-col gap-2 rounded-lg bg-slate-800 p-3 ring-1 ring-white/10 ring-inset;
    @apply transition-[opacity,background-color,box-shadow] duration-150 motion-reduce:transition-none;
    --progress-width: 100%;

    &.none {
      @apply bg-transparent ring-0 outline-1 -outline-offset-1 outline-white/15 outline-dashed;
    }

    &:not(.none):hover {
      @apply ring-white/20;
    }

    &.pinned {
      box-shadow: inset 0 0 0 1px --alpha(var(--color) / 70%);
      background: color-mix(in oklab, var(--color-slate-800), var(--color) 10%);
    }

    &.faded {
      @apply opacity-30;
    }
  }

  .title {
    @apply min-w-0 text-sm/5 font-semibold text-white;
  }

  .pick {
    @apply flex w-full cursor-pointer items-center gap-2 text-left outline-hidden;
    /* The whole card picks its chantier */
    @apply after:absolute after:inset-0 after:rounded-lg;
    @apply focus-visible:after:outline-2 focus-visible:after:outline-blue-500;
  }

  .color {
    @apply size-2.5 shrink-0 rounded-xs bg-(--color);
  }

  .words {
    @apply text-xs/4 text-slate-400 tabular-nums;
  }

  .first {
    @apply text-slate-200;
  }

  .late {
    @apply whitespace-nowrap text-red-400;
  }

  .others {
    @apply relative flex items-center gap-1 text-xs/5 text-slate-400;
  }
</style>
