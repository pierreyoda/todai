<script lang="ts">
import { TeamRecap } from "#domains/recap";
import SidePanel from "#shell/SidePanel.svelte";
</script>

<main>
  <SidePanel />
  <TeamRecap />
</main>

<style lang="postcss">
  @reference "tailwindcss";

  main {
    @apply flex h-full w-full;
  }
</style>
