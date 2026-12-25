<script lang="ts">
import { slide } from "svelte/transition";
import Button from "#shared/ui/atoms/Button.svelte";
import { resolve } from "$app/paths";
import type { Chantier } from "../model/types";
import type { AddedActions } from "../state/addedActions.svelte";

/** The chantiers that the user dismissed, once asked for: they can be brought back. */
type DismissedChantiersProps = {
  /** Shows nothing without any. */
  chantiers: readonly Chantier[];
  actions: AddedActions;
};
const { chantiers, actions }: DismissedChantiersProps = $props();

const id = $props.id();
let open = $state(false);
</script>

{#if chantiers.length > 0}
  <div class="mt-2 flex items-center gap-1">
    <Button
      variant="ghost"
      size="xs"
      class="text-slate-400!"
      aria-expanded={open}
      aria-controls={id}
      onclick={() => (open = !open)}
    >
      {open ? "Hide" : "Show"}
      {chantiers.length} dismissed
    </Button>
    {#if open && chantiers.length > 1}
      <Button
        variant="ghost"
        size="xs"
        class="text-slate-400!"
        disabled={chantiers.some(actions.isPending)}
        onclick={() => void actions.restore(chantiers)}
      >
        Restore all
      </Button>
    {/if}
  </div>
  <div {id}>
    {#if open}
      <ul
        class="dismissed"
        aria-label="Dismissed chantiers"
        transition:slide={{ duration: 150 }}
      >
        {#each chantiers as chantier (chantier.id)}
          <li class="chantier">
            <span class="color" style:background-color={chantier.color}></span>
            <a
              class="name"
              href={resolve("/(workspace)/chantiers/[id]", { id: chantier.id })}
            >
              {chantier.name}
            </a>
            <Button
              variant="ghost"
              size="xs"
              class="shrink-0 text-slate-300!"
              aria-label="Restore: {chantier.name}"
              disabled={actions.isPending(chantier)}
              onclick={() => void actions.restore([chantier])}
            >
              Restore
            </Button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .dismissed {
    @apply mt-1 flex flex-col;
  }

  .chantier {
    @apply flex items-center gap-4 rounded-lg py-1 pr-4 pl-4.5 hover:bg-white/3;
  }

  .color {
    @apply size-3 shrink-0 rounded-sm opacity-50;
  }

  .name {
    @apply min-w-0 flex-1 truncate rounded-sm text-sm/6 text-slate-400 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }
</style>
