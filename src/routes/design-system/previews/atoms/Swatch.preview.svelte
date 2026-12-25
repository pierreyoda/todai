<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Enters the group, on its picked color" },
  { keys: "Arrows", action: "Picks the next or the previous color" },
];
</script>

<script lang="ts">
  import Swatch from "#shared/ui/atoms/Swatch.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import Specimen from "../../Specimen.svelte";

  const SIZES = ["sm", "md"] as const;
  const id = $props.id();
  const [green, charcoal] = ["Green", "Charcoal"].map(
    (name) => RGB_COLOR_PRESETS.find(({ label }) => label === name)?.color ?? "",
  );
  let picked = $state.raw(RGB_COLOR_PRESETS[1]);
</script>

<Specimen title="A group">
  <Inline gap="lg" wrap role="radiogroup" aria-label="Color">
    {#each RGB_COLOR_PRESETS as preset (preset.color)}
      <Swatch
        name={id}
        color={preset.color}
        label={preset.label}
        selected={picked === preset}
        onchange={() => (picked = preset)}
      />
    {/each}
  </Inline>
  <Text as="span" role="status">{picked.label}</Text>
</Specimen>

<Specimen title="Sizes, and disabled">
  {#each SIZES as size (size)}
    <Swatch name="{id}-{size}" color={green} label="Green ({size})" {size} />
    <Swatch name="{id}-{size}" color={charcoal} label="Charcoal ({size})" {size} selected />
  {/each}
  <Swatch name="{id}-disabled" color={green} label="Green" disabled />
</Specimen>
