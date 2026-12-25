<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab, Shift+Tab", action: "Moves between the buttons" },
  { keys: "Enter, Space", action: "Activates the button" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
  import IconFolderOpen from "#shared/ui/icons/IconFolderOpen.svelte";
  import IconTrash from "#shared/ui/icons/IconTrash.svelte";
  import ButtonGroup from "#shared/ui/molecules/ButtonGroup.svelte";
  import Specimen from "../../Specimen.svelte";

  const ALIGNS = ["start", "center", "end", "between"] as const;
</script>

<Specimen title="Alignment" stacked>
  {#each ALIGNS as align (align)}
    <ButtonGroup {align} label="Actions, {align}">
      <Button variant="ghost">Cancel</Button>
      <Button variant="secondary">Save {align}</Button>
    </ButtonGroup>
  {/each}
</Specimen>

<Specimen title="Attached">
  <ButtonGroup attached label="Period">
    <Button variant="secondary" size="sm">Day</Button>
    <Button variant="secondary" size="sm">Week</Button>
    <Button variant="secondary" size="sm">Month</Button>
  </ButtonGroup>
  <ButtonGroup attached label="File">
    <IconButton variant="secondary" icon={IconArrowPath} label="Refresh" />
    <IconButton variant="secondary" icon={IconFolderOpen} label="Show" />
    <IconButton variant="secondary" icon={IconTrash} label="Delete" />
  </ButtonGroup>
</Specimen>

<Specimen title="Stacked">
  <ButtonGroup stacked class="w-56">
    <Button>Create a ticket</Button>
    <Button variant="secondary">Import some</Button>
  </ButtonGroup>
  <ButtonGroup stacked attached class="w-56">
    <Button variant="secondary">First</Button>
    <Button variant="secondary">Second</Button>
    <Button variant="secondary">Third</Button>
  </ButtonGroup>
</Specimen>
