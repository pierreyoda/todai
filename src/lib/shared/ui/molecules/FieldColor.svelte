<script lang="ts">
import Swatch from "../atoms/Swatch.svelte";
import { RGB_COLOR_PRESETS } from "../colorPresets.ts";

type FieldColorProps = {
  /** Bindable: the picked color, as "#RRGGBB", `null` until one is. */
  value: string | null;
};
let { value = $bindable() }: FieldColorProps = $props();
</script>

<div class="colors" role="group" aria-label="Color">
  {#each RGB_COLOR_PRESETS as { label, color } (color)}
    <Swatch
      {label}
      preset={color}
      selected={value === color}
      onPicked={() => (value = color)}
    />
  {/each}
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .colors {
    @apply grid grid-cols-[repeat(auto-fill,1.25rem)] justify-between gap-4 py-2;
  }
</style>
