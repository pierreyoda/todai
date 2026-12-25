<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Copies the value" },
];
</script>

<script lang="ts">
  import Code from "#shared/ui/atoms/Code.svelte";
  import CopyButton from "#shared/ui/molecules/CopyButton.svelte";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import Specimen from "../../Specimen.svelte";

  const SIZES = ["xs", "sm", "md", "lg"] as const;
</script>

<Specimen title="Next to its value">
  <Inline gap="xs">
    <Code>HARBOR-128</Code>
    <CopyButton value="HARBOR-128" />
  </Inline>
</Specimen>

<Specimen title="Sizes">
  {#each SIZES as size (size)}
    <CopyButton {size} value={size} label="Copy in {size}" />
  {/each}
  <CopyButton value="none" label="Disabled" disabled />
</Specimen>
