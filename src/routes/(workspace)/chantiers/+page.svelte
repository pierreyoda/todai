<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";

import { ChantierOverview, chantiersQueryOptions } from "#domains/planning";
import LoadingState from "#shared/ui/LoadingState.svelte";
import SidePanel from "#shell/SidePanel.svelte";

const chantiers = createQuery(() => chantiersQueryOptions);
</script>

<main>
  <SidePanel />
  {#if chantiers.data}
    <ChantierOverview chantiers={chantiers.data} />
  {:else}
    <LoadingState state={chantiers.isError ? "error" : "loading"}>
      {#snippet loading()}
        Loading the chantiers...
      {/snippet}
      {#snippet error()}
        Could not load the chantiers.
      {/snippet}
    </LoadingState>
  {/if}
</main>

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply flex h-full w-full;
  }
</style>
