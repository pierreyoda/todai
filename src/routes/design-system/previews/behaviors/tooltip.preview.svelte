<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "The focus shows the tooltip" },
  { keys: "Escape", action: "Hides it" },
];
</script>

<script lang="ts">
  import Pressable from "#shared/ui/atoms/Pressable.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import { tooltip } from "#shared/ui/behaviors/tooltip.ts";
  import Specimen from "../../Specimen.svelte";

  const SIDES = ["top", "right", "bottom", "left"] as const;
</script>

<Specimen title="Sides">
  {#each SIDES as side (side)}
    <Pressable shape="pill" {@attach tooltip(`On the ${side}`, { side })}>
      <Text as="span">{side}</Text>
    </Pressable>
  {/each}
</Specimen>

<Specimen title="With a shortcut">
  <Pressable shape="pill" {@attach tooltip("Search", { hint: "⌘K" })}>
    <Text as="span">Search</Text>
  </Pressable>
</Specimen>
