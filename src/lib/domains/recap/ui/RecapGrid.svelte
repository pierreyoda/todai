<script lang="ts">
import { PlanningBar } from "#domains/planning";
import { MemberAvatar } from "#domains/team";
import { resolve } from "$app/paths";
import {
  type ChantierRow,
  type ChantiersById,
  chantierRows,
} from "../model/chantiers";
import { progressOf } from "../model/recap";
import type { RecapColumn } from "../model/types";
import { describeCounts, describeLeft, plural } from "../model/words";

/** Who does what at a glance: a row for each chantier, and a column for each person. */
type RecapGridProps = {
  columns: readonly RecapColumn[];
  chantiers: ChantiersById;
  onlyInProgress: boolean;
  /** How to call the people, by their ID. */
  names: ReadonlyMap<string, string>;
};
const { columns, chantiers, onlyInProgress, names }: RecapGridProps = $props();

const { rows, dismissed } = $derived(
  chantierRows(columns, chantiers, onlyInProgress),
);
let showsDismissed = $state(false);
</script>

{#snippet line({ chantier, cells, people }: ChantierRow)}
  <tr
    class={[chantier?.isDismissed && "dismissed"]}
    style:--color={chantier?.color ?? "var(--color-slate-400)"}
  >
    <th scope="row">
      <div class="chantier">
        {#if chantier}
          <span class="color"></span>
          <a
            class="name"
            title={chantier.name}
            href={resolve("/(workspace)/chantiers/[id]", { id: chantier.id })}
          >
            {chantier.name}
          </a>
        {:else}
          <span class="name">No chantier</span>
        {/if}
        <span class="people">
          {people > 0 ? plural(people, "person", "people") : "Nobody"}
        </span>
      </div>
    </th>
    {#each cells as counts, index (index)}
      {#if counts}
        <td
          title={`${columns[index]?.person?.name ?? "Nobody"}: ${describeCounts(counts)}`}
        >
          <div class="cell">
            <PlanningBar progress={progressOf(counts)} color="var(--color)" />
            {describeLeft(counts)}
          </div>
        </td>
      {:else}
        <td><span class="dot" aria-hidden="true"></span></td>
      {/if}
    {/each}
  </tr>
{/snippet}

<div class="frame">
  {#if rows.length + dismissed.length === 0}
    <p class="empty">Nothing in progress</p>
  {:else}
    <div class="scroller">
      <table>
        <thead>
          <tr>
            <th scope="col">Chantier</th>
            {#each columns as { person } (person?.id)}
              <th scope="col" title={person?.name}>
                <div class="person">
                  {#if person}
                    <MemberAvatar
                      name={person.name}
                      size="md"
                      isMe={person.isMe}
                    />
                    <span class="short">{names.get(person.id)}</span>
                  {:else}
                    <span class="nobody" aria-hidden="true"></span>
                    <span class="short">Nobody</span>
                  {/if}
                </div>
              </th>
            {/each}
          </tr>
        </thead>
        <tbody>
          {#each rows as row (row.chantier?.id)}
            {@render line(row)}
          {/each}
          {#if dismissed.length > 0}
            <tr class="more">
              <th scope="row" colspan={columns.length + 1}>
                <button
                  type="button"
                  aria-expanded={showsDismissed}
                  onclick={() => (showsDismissed = !showsDismissed)}
                >
                  {showsDismissed ? "Hide" : "Show"}
                  {plural(dismissed.length, "dismissed chantier")}
                </button>
              </th>
            </tr>
          {/if}
          {#if showsDismissed}
            {#each dismissed as row (row.chantier?.id)}
              {@render line(row)}
            {/each}
          {/if}
        </tbody>
      </table>
    </div>
  {/if}
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .frame {
    @apply flex min-h-0 flex-1 flex-col px-6 pb-6;
    /* Opaque, for what stays while the rest scrolls under it */
    --head: color-mix(in oklab, var(--color-slate-900), white 4%);
    --side: color-mix(in oklab, var(--color-slate-900), white 2%);
  }

  .scroller {
    @apply min-h-0 overflow-auto overscroll-contain rounded-xl border border-white/8;
  }

  .empty {
    @apply py-10 text-center text-sm text-slate-500;
  }

  /* Separate borders: those of what stays would scroll away otherwise */
  table {
    @apply w-full border-separate border-spacing-0 text-left;
  }

  thead th {
    @apply sticky top-0 z-10 min-w-29 border-b border-white/8 px-2 py-2.5 text-[13px]/5 font-medium text-slate-300;
    background: var(--head);
  }

  /* Above the cells that are see-through too */
  tr > th:first-child {
    @apply sticky left-0 z-1 px-3;
  }

  tr:not(.more) > th:first-child {
    @apply border-r border-white/8;
  }

  thead th:first-child {
    @apply z-20 w-72 min-w-44 sm:min-w-64;
  }

  tbody th {
    @apply font-normal;
    background: var(--side);
  }

  tbody tr:not(:last-child) > * {
    @apply border-b border-white/5;
  }

  .person {
    @apply flex flex-col items-center gap-1;
  }

  .short {
    @apply max-w-28 truncate;
  }

  .nobody {
    @apply size-7 rounded-full border border-dashed border-slate-500;
  }

  .chantier {
    @apply grid max-w-72 grid-cols-[--spacing(2.5)_minmax(0,1fr)] items-center gap-x-2.5 py-2;
  }

  .color {
    @apply size-2.5 rounded-xs bg-(--color);
  }

  .name {
    @apply col-start-2 truncate rounded-sm text-sm/5 font-medium text-white;
  }

  a.name {
    @apply underline-offset-2 hover:underline focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .people {
    @apply col-start-2 text-xs/4 text-slate-400 tabular-nums;
  }

  td {
    @apply px-2 text-center align-middle;
  }

  .cell {
    @apply flex flex-col items-center gap-1.5 text-xs/4 whitespace-nowrap text-slate-300 tabular-nums;
    --progress-width: --spacing(16);
  }

  .dot {
    @apply inline-block size-0.5 rounded-full bg-slate-600 align-middle;
  }

  .dismissed {
    .name {
      @apply text-slate-400;
    }

    .color {
      @apply opacity-60;
    }

    .cell {
      @apply opacity-60;
    }
  }

  .more button {
    @apply sticky left-3 my-1.5 cursor-pointer rounded-md py-0.5 text-xs/5 text-slate-400 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }
</style>
