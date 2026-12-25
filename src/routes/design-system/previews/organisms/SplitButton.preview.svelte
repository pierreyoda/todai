<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Moves between the action and its menu" },
  { keys: "Enter, Space", action: "Activate the action, or open the menu" },
  { keys: "Down arrow", action: "Opens the menu" },
  { keys: "Escape", action: "Closes it, back to its button" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
  import SplitButton from "#shared/ui/organisms/SplitButton.svelte";
  import Specimen from "../../Specimen.svelte";

  const VARIANTS = ["primary", "secondary", "ghost", "danger"] as const;
  const SIZES = ["xs", "sm", "md", "lg"] as const;
  let last = $state("nothing");
</script>

{#snippet menu()}
  <DropdownItem onclick={() => (last = "Send later")}>Send later</DropdownItem>
  <DropdownItem onclick={() => (last = "Send a copy")}>
    Send a copy
  </DropdownItem>
{/snippet}

<Specimen title="Variants">
  {#each VARIANTS as variant (variant)}
    <SplitButton
      {variant}
      {menu}
      menuLabel="Other ways, {variant}"
      onclick={() => (last = `Send, ${variant}`)}
    >
      Send {variant}
    </SplitButton>
  {/each}
  <Text as="span" role="status">Last action: {last}</Text>
</Specimen>

<Specimen title="Sizes">
  {#each SIZES as size (size)}
    <SplitButton {size} variant="secondary" {menu}>{size}</SplitButton>
  {/each}
</Specimen>

<Specimen title="States">
  <SplitButton disabled {menu}>Disabled</SplitButton>
  <SplitButton pending {menu}>Pending</SplitButton>
</Specimen>
