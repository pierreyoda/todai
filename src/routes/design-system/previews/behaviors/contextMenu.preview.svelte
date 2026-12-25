<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Shift + F10, Menu", action: "Opens the menu of the focused row" },
  { keys: "Escape", action: "Closes it, back to the row" },
];
</script>

<script lang="ts">
  import Pressable from "#shared/ui/atoms/Pressable.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import { contextMenu } from "#shared/ui/behaviors/contextMenu.ts";
  import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
  import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
  import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
  import Specimen from "../../Specimen.svelte";

  let open = $state(false);
  let row = $state<HTMLElement>();
</script>

<Specimen title="Right click, or the keyboard" stacked>
  <div bind:this={row} {@attach contextMenu(() => (open = true))}>
    <Pressable>
      <Text as="span">Harbor</Text>
    </Pressable>
  </div>
  <Dropdown bind:open anchor={row}>
    <DropdownMenu label="Actions of the harbor">
      <DropdownItem>Rename</DropdownItem>
      <DropdownItem>Move</DropdownItem>
    </DropdownMenu>
  </Dropdown>
</Specimen>
