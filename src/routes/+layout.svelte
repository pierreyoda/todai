<script lang="ts">
import "../app.css";
import { QueryClientProvider } from "@tanstack/svelte-query";
import { onMount, type Snippet } from "svelte";

import { queryClient } from "#shared/ipc/queryClient.ts";
import Toaster from "#shared/ui/organisms/Toaster.svelte";
import AppFrame from "#shell/AppFrame.svelte";
import { theme } from "#shell/themeState.svelte.ts";
import { page } from "$app/state";

type LayoutProps = {
  children: Snippet;
};

let { children }: LayoutProps = $props();

onMount(() => theme.start());
</script>

<QueryClientProvider client={queryClient}>
  <div class="w-screen h-screen">
    <!-- Not a page of the application -->
    {#if page.route.id === "/design-system"}
      {@render children()}
    {:else}
      <AppFrame>{@render children()}</AppFrame>
    {/if}
  </div>
  <Toaster />
</QueryClientProvider>
