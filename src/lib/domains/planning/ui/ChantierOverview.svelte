<script lang="ts">
import Button from "#shared/ui/Button.svelte";
import IconArrowDownTray from "#shared/ui/icons/IconArrowDownTray.svelte";
import { resolve } from "$app/paths";
import { chantiersByState } from "../model/chantiers";
import type { Chantier } from "../model/types";
import ChantierUpsertModal from "./ChantierUpsertModal.svelte";
import PlanningOverview from "./PlanningOverview.svelte";
import PlanningProgress from "./PlanningProgress.svelte";

type ChantierOverviewProps = {
  chantiers: readonly Chantier[];
  onImport: () => void;
};
const { chantiers, onImport }: ChantierOverviewProps = $props();

const byState = $derived(chantiersByState(chantiers));
const sections = $derived([
  { title: "In progress", items: byState.active },
  { title: "Completed", items: byState.completed },
]);

let creating = $state(false);
</script>

<PlanningOverview
  title="Chantiers"
  subtitle="Bodies of work that tickets are part of, whenever they're planned."
  createLabel="New chantier"
  onCreate={() => (creating = true)}
  {sections}
  empty="No chantiers yet. Create one, then add tickets to it from its page or from their menu."
  hrefOf={({ id }) => resolve("/(workspace)/chantiers/[id]", { id })}
>
  {#snippet actions()}
    <Button style="outline" onclick={onImport}>
      <IconArrowDownTray class="self-center" />
      Import from Notion
    </Button>
  {/snippet}
  {#snippet item(chantier)}
    <span class="color" style:background-color={chantier.color}></span>
    <span class="name">{chantier.name}</span>
    <span class="progress">
      <PlanningProgress progress={chantier} color={chantier.color} />
    </span>
  {/snippet}
</PlanningOverview>
{#if creating}
  <ChantierUpsertModal bind:show={creating} />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .color {
    @apply size-3 shrink-0 rounded-sm;
  }

  .name {
    @apply min-w-0 flex-1 truncate text-sm/6 font-medium text-white;
  }

  /* As wide for all, so that the bars line up */
  .progress {
    @apply w-72 shrink-0;
  }
</style>
