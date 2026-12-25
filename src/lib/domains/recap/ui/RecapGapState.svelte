<script lang="ts">
import type { Sprint } from "#domains/planning";
import Button from "#shared/ui/atoms/Button.svelte";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import type { RecapGap } from "../model/gaps";

/** Why Team Recap has nothing to show, and what to do about it. */
type RecapGapStateProps = {
  gap: RecapGap;
  sprint: Sprint | undefined;
  /** The title of the database of the tickets in Notion. */
  database: string;
  /** To sync the tickets of the sprint. */
  onSync: () => void;
};
const { gap, sprint, database, onSync }: RecapGapStateProps = $props();

const openSprints = () => goto(resolve("/(workspace)/sprints"));
const state = $derived.by(() => {
  switch (gap) {
    case "people":
      return {
        title: "Who is in your team?",
        text: "Choose people from Notion, and see here who works on which chantier, sprint after sprint.",
        label: "Choose people",
        act: () => goto(`${resolve("/settings/team")}#recap-people`),
      };
    case "syncedTickets":
      return {
        title: "No tickets from Notion yet",
        text: "The people come from the tickets in Notion. Sync a sprint first.",
        label: "Open the sprints",
        act: openSprints,
      };
    case "sprint":
      return {
        title: "There is no sprint yet",
        text: "Team Recap shows the tickets of one sprint at a time.",
        label: "Open the sprints",
        act: openSprints,
      };
    case "sprintSync":
      return {
        title: `The tickets of ${sprint?.name} aren't synced yet`,
        text: "Sync them from Notion to see who has each one.",
        label: "Sync its tickets",
        act: onSync,
      };
    case "connection":
      return {
        title: "Who has each ticket?",
        text: "Connect this workspace to Notion to see who has each ticket.",
        label: "Connect Notion",
        act: () => goto(resolve("/settings/integrations")),
      };
    case "peopleColumn":
      return {
        title: "Who has each ticket?",
        text: `Your ${database || "tickets"} database has no column that tells who has each ticket.`,
      };
  }
});
</script>

<div class="gap">
  <!-- Columns to be -->
  <div class="columns" aria-hidden="true">
    {#each [2, 1, 3] as cards (cards)}
      <span class="column">
        <span class="person"></span>
        {#each { length: cards }}
          <span class="card"></span>
        {/each}
      </span>
    {/each}
  </div>
  <h2 class="title">{state.title}</h2>
  <p class="text">{state.text}</p>
  {#if state.act}
    <Button onclick={state.act}>{state.label}</Button>
  {/if}
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .gap {
    @apply m-auto flex max-w-sm flex-col items-center gap-3 p-6 text-center;
  }

  .columns {
    @apply mb-3 flex gap-3;
  }

  .column {
    @apply flex h-28 w-20 flex-col gap-2 rounded-lg border border-dashed border-white/15 p-2;
  }

  .person {
    @apply size-6 rounded-full bg-slate-700;
  }

  .card {
    @apply h-4 rounded-sm bg-white/6;
  }

  .title {
    @apply text-lg/6 font-semibold text-balance text-white;
  }

  .text {
    @apply mb-2 text-sm/5 text-slate-400;
  }
</style>
