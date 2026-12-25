<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Activates the button" },
  { keys: "Enter", action: "Opens the link" },
  { keys: "Escape", action: "Hides the tooltip" },
];
</script>

<script lang="ts">
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
  import IconFlag from "#shared/ui/icons/IconFlag.svelte";
  import IconPencilSquare from "#shared/ui/icons/IconPencilSquare.svelte";
  import IconPlus from "#shared/ui/icons/IconPlus.svelte";
  import IconTrash from "#shared/ui/icons/IconTrash.svelte";
  import Specimen from "../../Specimen.svelte";

  const SIZES = ["xs", "sm", "md", "lg"] as const;
  let count = $state(0);
  let flagged = $state(true);
</script>

<Specimen title="Variants">
  <IconButton icon={IconPencilSquare} label="Edit" hint="E" onclick={() => count++} />
  <IconButton icon={IconPlus} label="Add" variant="secondary" onclick={() => count++} />
  <IconButton icon={IconTrash} label="Delete" variant="danger" onclick={() => count++} />
  <Text as="span" role="status">Pressed {count} times</Text>
</Specimen>

<Specimen title="Sizes">
  {#each SIZES as size (size)}
    <IconButton icon={IconPlus} label="Add ({size})" {size} variant="secondary" />
  {/each}
</Specimen>

<Specimen title="States">
  <IconButton
    icon={IconFlag}
    label="Urgent"
    pressed={flagged}
    onclick={() => (flagged = !flagged)}
  />
  <IconButton icon={IconPencilSquare} label="More" aria-expanded="true" />
  <IconButton icon={IconPlus} label="Not available" disabled />
  <IconButton icon={IconPlus} label="Adding" pending onclick={() => count++} />
  <IconButton icon={IconArrowTopRightOnSquare} label="Open" href="#harbor" />
  <IconButton icon={IconFlag} label="With a tone" tone="accent" />
</Specimen>
