<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Stays in the drawer" },
  { keys: "Escape", action: "Closes it, back to its button" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Drawer from "#shared/ui/organisms/Drawer.svelte";
  import Specimen from "../../Specimen.svelte";

  const SIZES = ["sm", "md", "lg"] as const;
  let size = $state<(typeof SIZES)[number]>("md");
  let side = $state<"left" | "right">("right");
  let show = $state(false);

  const open = (value: typeof side, width: typeof size = "md") => {
    side = value;
    size = width;
    show = true;
  };
</script>

<Specimen title="Sides">
  <Button variant="secondary" onclick={() => open("right")}>Right</Button>
  <Button variant="secondary" onclick={() => open("left")}>Left</Button>
</Specimen>

<Specimen title="Sizes">
  {#each SIZES as value (value)}
    <Button variant="secondary" onclick={() => open("right", value)}>
      {value}
    </Button>
  {/each}
</Specimen>

<Drawer title="Lighthouse" {side} {size} bind:show>
  <Text>It shows the way to the harbor, also at night.</Text>
  {#snippet actions()}
    <Button variant="secondary" onclick={() => (show = false)}>Done</Button>
  {/snippet}
</Drawer>
