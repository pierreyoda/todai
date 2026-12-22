<script lang="ts">
import { syncWindows } from "../state/syncWindows.svelte";
import ConflictsModal from "./ConflictsModal.svelte";
import PullModal from "./PullModal.svelte";
import PushModal from "./PushModal.svelte";

/** The window of `syncWindows`: to have once on each page that can open one. */

const onShownChanged = (shown: boolean) => {
  if (!shown) syncWindows.close();
};
</script>

<!-- Created each time one is opened: it starts over -->
{#if syncWindows.current === "pull"}
  <PullModal bind:show={() => true, onShownChanged} />
{:else if syncWindows.current === "push"}
  <PushModal bind:show={() => true, onShownChanged} />
{:else if syncWindows.current === "conflicts"}
  <ConflictsModal bind:show={() => true, onShownChanged} />
{/if}
