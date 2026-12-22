<script lang="ts">
import type { Snippet } from "svelte";
import { MarkdownContent } from "#core/markdown";
import Button from "#shared/ui/Button.svelte";
import ErrorBanner from "#shared/ui/ErrorBanner.svelte";
import { formatDateTime } from "#shared/utils/timestamps.ts";
import { goto } from "$app/navigation";
import { resolve } from "$app/paths";
import { createToggleChantierMutation } from "../api/mutations";
import type { Chantier } from "../model/types";
import ChantierUpsertModal from "./ChantierUpsertModal.svelte";
import PlanningHeader from "./PlanningHeader.svelte";
import PlanningProgress from "./PlanningProgress.svelte";

type ChantierHeaderProps = {
  chantier: Chantier;
  /** After its own buttons, e.g. how to show its tickets. */
  actions?: Snippet;
};
const { chantier, actions: pageActions }: ChantierHeaderProps = $props();

const toggle = createToggleChantierMutation();
const completed = $derived(!!chantier.completedAt);
let editing = $state(false);
</script>

<PlanningHeader title={chantier.name}>
  {#snippet leading()}
    <span class="color" style:background-color={chantier.color}></span>
  {/snippet}
  {#snippet actions()}
    <Button
      style="outline"
      size="sm"
      disabled={toggle.isPending}
      onclick={() =>
        toggle.mutate({ id: chantier.id, completed: !completed })}
    >
      {completed ? "Reopen" : "Complete"}
    </Button>
    <Button style="outline" size="sm" onclick={() => (editing = true)}>
      Edit
    </Button>
    {@render pageActions?.()}
  {/snippet}
  {#snippet details()}
    <PlanningProgress progress={chantier} color={chantier.color} />
    {#if chantier.completedAt}
      <span>Completed: {formatDateTime(chantier.completedAt)}</span>
    {/if}
  {/snippet}
  {#if toggle.error}
    <ErrorBanner title="Could not change the chantier" error={toggle.error} />
  {/if}
  {#if chantier.description}
    <div class="description">
      <MarkdownContent content={chantier.description} />
    </div>
  {/if}
</PlanningHeader>
{#if editing}
  <ChantierUpsertModal
    bind:show={editing}
    existing={chantier}
    onDeleted={() => goto(resolve("/(workspace)/chantiers"))}
  />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .color {
    @apply size-3.5 shrink-0 rounded-sm;
  }

  /* Scrolls on its own, so that the tickets stay in view */
  .description {
    @apply max-h-40 max-w-prose overflow-y-auto text-sm text-slate-300;
  }
</style>
