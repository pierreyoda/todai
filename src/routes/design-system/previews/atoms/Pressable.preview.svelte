<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Activates it" },
  { keys: "Enter", action: "Opens the link" },
];
</script>

<script lang="ts">
  import Dot from "#shared/ui/atoms/Dot.svelte";
  import Pressable from "#shared/ui/atoms/Pressable.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Specimen from "../../Specimen.svelte";

  const SHAPES = ["row", "card", "pill", "bare"] as const;
  let count = $state(0);
</script>

<Specimen title="Shapes" stacked>
  {#each SHAPES as shape (shape)}
    <div class="w-72">
      <Pressable {shape} onclick={() => count++}>
        <Dot hue="blue" />
        <Text as="span" size="control">{shape}</Text>
      </Pressable>
    </div>
  {/each}
  <Text role="status">Pressed {count} times</Text>
</Specimen>

<Specimen title="Selected" stacked>
  {#each SHAPES.slice(0, 3) as shape (shape)}
    <div class="w-72">
      <Pressable {shape} selected aria-pressed="true">
        <Text as="span" size="control" level="strong">{shape}</Text>
      </Pressable>
    </div>
  {/each}
</Specimen>

<Specimen title="Disabled, or a link">
  <Pressable shape="pill" disabled>Disabled</Pressable>
  <Pressable shape="pill" href="#lighthouse">A link</Pressable>
</Specimen>
