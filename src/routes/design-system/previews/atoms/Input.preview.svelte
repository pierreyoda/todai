<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Letters", action: "Types a text" },
  { keys: "Tab", action: "Leaves the field" },
];
</script>

<script lang="ts">
  import Icon from "#shared/ui/atoms/Icon.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import Input from "#shared/ui/atoms/Input.svelte";
  import IconMagnifyingGlass from "#shared/ui/icons/IconMagnifyingGlass.svelte";
  import IconXMark from "#shared/ui/icons/IconXMark.svelte";
  import Specimen from "../../Specimen.svelte";

  const SIZES = ["xs", "sm", "md", "lg"] as const;
  let text = $state("Harbor");
</script>

<Specimen title="Sizes">
  {#each SIZES as size (size)}
    <Input {size} class="w-40" aria-label="Size {size}" placeholder={size} />
  {/each}
</Specimen>

<Specimen title="Content">
  <Input class="w-60" aria-label="With an icon" placeholder="Lighthouse">
    {#snippet leading()}<Icon icon={IconMagnifyingGlass} />{/snippet}
  </Input>
  <Input class="w-60" aria-label="With a button" bind:value={text}>
    {#snippet trailing()}
      <IconButton
        icon={IconXMark}
        label="Clear"
        size="xs"
        onclick={() => (text = "")}
      />
    {/snippet}
  </Input>
  <Input class="w-60" aria-label="Monospace" mono value="/harbor/lighthouse" />
</Specimen>

<Specimen title="States">
  <Input class="w-40" aria-label="Invalid" invalid value="Not this" />
  <Input class="w-40" aria-label="Read-only" readonly value="Read-only" />
  <Input class="w-40" aria-label="Disabled" disabled value="Disabled" />
</Specimen>
