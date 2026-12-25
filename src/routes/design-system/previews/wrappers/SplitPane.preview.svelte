<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Left, Right", action: "Change the size of the parts" },
  { keys: "Home, End", action: "Go to the smallest and largest sizes" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Surface from "#shared/ui/atoms/Surface.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import SplitPane from "#shared/ui/wrappers/SplitPane.svelte";
  import Stack from "#shared/ui/wrappers/Stack.svelte";
  import Specimen from "../../Specimen.svelte";

  let ratio = $state(0.5);
  let collapsed = $state(false);
  let shown = $state<"start" | "end">("start");
</script>

{#snippet start()}
  <Surface padding="md"><Text>First</Text></Surface>
{/snippet}

{#snippet end()}
  <Surface padding="md"><Text>Second</Text></Surface>
{/snippet}

<Specimen title="Shares" stacked>
  <SplitPane {start} {end} class="h-24" />
  <SplitPane {start} {end} ratio={0.7} gap="sm" class="h-24" />
</Specimen>

<Specimen title="One of a fixed width, after a line" stacked>
  <SplitPane {start} {end} aside="end" divided gap="xl" class="h-24" />
</Specimen>

<Specimen title="Changed by the user" stacked>
  <SplitPane
    {start}
    {end}
    bind:ratio
    resizable
    resizeLabel="Width of the first card"
    class="h-24"
  />
  <Text role="status" level="muted">{Math.round(ratio * 100)}%</Text>
</Specimen>

<Specimen title="Too narrow: one under the other, or one at a time">
  <SplitPane {start} {end} collapseBelow="sm" class="w-72 flex-none" />
  <Stack class="w-72">
    {#if collapsed}
      <Button
        variant="secondary"
        size="sm"
        onclick={() => (shown = shown === "start" ? "end" : "start")}
      >
        Show the other one
      </Button>
    {/if}
    <SplitPane {start} {end} collapseBelow="sm" bind:collapsed {shown} />
  </Stack>
</Specimen>
