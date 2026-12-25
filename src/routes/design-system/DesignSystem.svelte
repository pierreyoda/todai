<script lang="ts">
import { page } from "$app/state";
import PreviewBrowser from "./PreviewBrowser.svelte";
import PreviewCard from "./PreviewCard.svelte";
import { previews } from "./previews";

/*
 * The tokens and the shared components, in all their states: only in development.
 * `?only=atoms/Button` shows a single component without anything around it, for the tests.
 */
const only = $derived(page.url.searchParams.get("only"));
const load = $derived(only ? previews[only] : undefined);
</script>

<svelte:head>
  {#if only}<title>Design system</title>{/if}
</svelte:head>

{#if only}
  <main class="h-full overflow-y-auto">
    <div class="m-6">
      {#if load}<PreviewCard name={only} {load} />{/if}
    </div>
  </main>
{:else}
  <PreviewBrowser />
{/if}
