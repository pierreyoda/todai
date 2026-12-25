<script lang="ts">
import type { UUID } from "node:crypto";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import type { ChantierCards } from "../model/chantiers";
import type { ChantierGroup, RecapPerson, RecapTicket } from "../model/types";
import { describeLeft, plural } from "../model/words";
import type { ChantierFocus } from "../state/chantierFocus.svelte";
import ChantierCard from "./ChantierCard.svelte";

/** What someone does, chantier by chantier: the dismissed and finished ones take less room. */
type ChantierCardsProps = {
  groups: ChantierCards;
  /** Whose cards they are: `null` for nobody's. */
  person: RecapPerson | null;
  /** Who has tickets of each chantier. */
  peopleOf: ReadonlyMap<UUID, readonly RecapPerson[]>;
  focus: ChantierFocus;
  onOpen: (id: RecapTicket["id"]) => void;
};
const { groups, person, peopleOf, focus, onOpen }: ChantierCardsProps =
  $props();

const FIRST_DISMISSED = 5;

const id = $props.id();
const { cards, dismissed, finished } = $derived(groups);
let showsDismissed = $state(false);
const shownDismissed = $derived(
  showsDismissed ? dismissed : dismissed.slice(0, FIRST_DISMISSED),
);
const othersOf = ({ chantier }: ChantierGroup) =>
  (chantier && peopleOf.get(chantier.id)?.filter((it) => it !== person)) || [];
</script>

{#each cards as group (group.chantier?.id)}
  <ChantierCard {group} others={othersOf(group)} {focus} {onOpen} />
{/each}
{#if dismissed.length > 0}
  <section aria-labelledby={id}>
    <h3 {id} class="label">Dismissed chantiers</h3>
    <ul class="dismissed">
      {#each shownDismissed as { chantier, counts } (chantier?.id)}
        {#if chantier}
          <li>
            <button
              type="button"
              class={[
                "line",
                focus.pinned === chantier.id && "pinned",
                focus.isFaded(chantier.id) && "faded",
              ]}
              style:--color={chantier.color}
              title={chantier.name}
              aria-pressed={focus.pinned === chantier.id}
              onpointerenter={() => focus.hover(chantier.id)}
              onpointerleave={() => focus.hover(null)}
              onclick={() => focus.toggle(chantier.id)}
            >
              <span class="color"></span>
              <span class="name">{chantier.name}</span>
              <span class="count">{describeLeft(counts)}</span>
            </button>
          </li>
        {/if}
      {/each}
    </ul>
    {#if dismissed.length > FIRST_DISMISSED}
      <button
        type="button"
        class="more"
        aria-expanded={showsDismissed}
        onclick={() => (showsDismissed = !showsDismissed)}
      >
        {showsDismissed
          ? "Show less"
          : `${dismissed.length - FIRST_DISMISSED} more`}
      </button>
    {/if}
  </section>
{/if}
{#if finished.length > 0}
  <Collapse>
    {#snippet summary()}
      <span class="text-xs/5 font-normal text-slate-400">
        {plural(finished.length, "finished chantier")}
      </span>
    {/snippet}
    <div class="finished">
      {#each finished as group (group.chantier?.id)}
        <ChantierCard {group} others={othersOf(group)} {focus} {onOpen} />
      {/each}
    </div>
  </Collapse>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .label {
    @apply px-1 pt-1 pb-1.5 text-xs/4 text-slate-400/80;
  }

  .dismissed {
    @apply flex flex-col gap-1;
  }

  .line {
    @apply flex w-full cursor-pointer items-center gap-2 rounded-md px-2.5 py-1 text-left text-[13px]/5 text-slate-400 ring-1 ring-white/6 ring-inset;
    @apply transition-[opacity,background-color] duration-150 hover:bg-white/4 motion-reduce:transition-none;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;

    &.pinned {
      @apply text-white;
      box-shadow: inset 0 0 0 1px --alpha(var(--color) / 70%);
      background: --alpha(var(--color) / 10%);
    }

    &.faded {
      @apply opacity-30;
    }
  }

  .color {
    @apply size-2 shrink-0 rounded-xs bg-(--color) opacity-60;
  }

  .name {
    @apply min-w-0 flex-1 truncate;
  }

  .count {
    @apply shrink-0 text-xs text-slate-400/80 tabular-nums;
  }

  .more {
    @apply mt-1 cursor-pointer rounded-md px-2.5 py-0.5 text-xs/5 text-slate-400 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  /* Room for the outlines, which would be cut */
  .finished {
    @apply flex flex-col gap-2 p-0.5;
  }
</style>
