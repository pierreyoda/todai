<script lang="ts">
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import { countTickets } from "../model/messages";
import {
  countOfTeam,
  countPicked,
  isEverythingPicked,
  isNothingPicked,
  PICK_NOTHING,
  pickEverything,
  type TeamPick,
  togglePick,
} from "../model/teams";
import type { SprintTeamChoices } from "../model/types";

/** Picks the teams whose tickets a sprint has. */
type SprintTeamsPickerProps = {
  choices: SprintTeamChoices;
  pick: TeamPick;
  onPick: (pick: TeamPick) => void;
  /** To read the teams of another column of the tickets. */
  onColumn: (columnId: string) => void;
  /** Whether todai can tell the tickets of the user. */
  knowsMine: boolean;
};
const { choices, pick, onPick, onColumn, knowsMine }: SprintTeamsPickerProps =
  $props();

let isChangingColumn = $state(false);
const isAll = $derived(isEverythingPicked(choices, pick));
const total = $derived(countPicked(choices.groups, pick));
</script>

{#snippet row(id: string | null, name: string, isChecked: boolean, isMine: boolean)}
  <li>
    <label class="choice">
      <input
        type="checkbox"
        checked={isChecked}
        onchange={() => onPick(togglePick(pick, id))}
      />
      <span class={["name", (id === null || !name) && "untitled"]}>
        {name || "Untitled"}
      </span>
      {#if isMine}<span class="mine">Your team</span>{/if}
      <span class="count">{countOfTeam(choices.groups, id)}</span>
    </label>
  </li>
{/snippet}

<div class="picker">
  <div class="top">
    <label class="choice all">
      <input
        type="checkbox"
        checked={isAll}
        indeterminate={!isAll && !isNothingPicked(pick)}
        onchange={() => onPick(isAll ? PICK_NOTHING : pickEverything(choices))}
      />
      <span class="name">All the teams</span>
    </label>
    <p class="total" role="status">
      {total.picked} of {countTickets(total.all)}
    </p>
  </div>
  <div class="scroll-area">
    <ul class="teams" aria-label="Teams">
      {#each choices.teams as { id, name, isMine } (id)}
        {@render row(id, name, pick.teamIds.has(id), isMine)}
      {/each}
      {@render row(null, "No team", pick.withoutTeam, false)}
    </ul>
  </div>
</div>
{#if knowsMine}
  <p class="hint">Your own tickets always come, whatever their team.</p>
{/if}
{#if choices.column && choices.columns.length > 1}
  {#if isChangingColumn}
    <FieldSelect
      label="Column with the teams"
      options={choices.columns.map(({ id, name }) => ({
        value: id,
        label: name,
      }))}
      bind:value={() => choices.column?.id ?? null, (id) => id && onColumn(id)}
    />
  {:else}
    <p class="hint">
      From the column “{choices.column.name}”.
      <button
        type="button"
        class="change"
        onclick={() => (isChangingColumn = true)}
      >
        Use another one
      </button>
    </p>
  {/if}
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .picker {
    @apply flex flex-col gap-2;
  }

  .top {
    @apply flex items-center justify-between gap-3 pr-3;
  }

  /* Scrolls alone, with the total always in view. Its padding is for the outlines. */
  .scroll-area {
    @apply -m-1 max-h-[clamp(8rem,100dvh-26rem,28rem)] overflow-y-auto overscroll-contain p-1;
  }

  .teams {
    @apply divide-y divide-white/5 rounded-lg bg-white/3 ring-1 ring-white/10 ring-inset;
  }

  .choice {
    @apply flex min-w-0 cursor-pointer items-center gap-2.5 px-3 py-2;

    input {
      @apply size-4 shrink-0 accent-pink-500;
    }
  }

  .teams .choice:hover {
    @apply bg-white/3;
  }

  .name {
    @apply min-w-0 truncate text-sm/5 text-white;

    &.untitled {
      @apply text-slate-400;
    }
  }

  .mine {
    @apply shrink-0 rounded-full bg-pink-400/12 px-2 text-xs/5 text-pink-300;
  }

  .count {
    @apply ml-auto shrink-0 pl-2 text-xs text-slate-400 tabular-nums;
  }

  .total {
    @apply shrink-0 text-xs text-slate-400 tabular-nums;
  }

  .change {
    @apply cursor-pointer rounded-sm font-medium text-pink-400 underline underline-offset-2 hover:text-pink-300;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .hint {
    @apply text-[13px]/5 text-slate-400;
  }
</style>
