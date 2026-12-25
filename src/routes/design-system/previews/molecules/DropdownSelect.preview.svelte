<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space, Down arrow", action: "Opens the menu" },
  { keys: "Arrows", action: "Move between the values" },
  { keys: "Enter", action: "Picks the value" },
  { keys: "Escape", action: "Closes the menu, back to the button" },
];
</script>

<script lang="ts">
  import Avatar from "#shared/ui/atoms/Avatar.svelte";
  import Dot from "#shared/ui/atoms/Dot.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
  import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
  import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
  import Field from "#shared/ui/molecules/Field.svelte";
  import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
  import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
  import Specimen from "../../Specimen.svelte";

  const PLACES = ["Harbor", "Lighthouse", "Pier"];
  let place = $state<string | null>("Harbor");
</script>

{#snippet menu()}
  <DropdownMenu keepOpenOnClick={false}>
    <DropdownItem selected={place === null} onclick={() => (place = null)}>
      Nowhere
    </DropdownItem>
    {#each PLACES as name (name)}
      <DropdownItem selected={place === name} onclick={() => (place = name)}>
        {name}
      </DropdownItem>
    {/each}
  </DropdownMenu>
{/snippet}

<Specimen title="In a field">
  <Field label="Place" hint="Where it takes place">
    {#snippet children(control)}
      <Dropdown>
        <DropdownSelect {...control} none={!place} class="w-56">
          {#snippet leading()}
            {#if place}<Dot tone="accent" />{/if}
          {/snippet}
          {place ?? "Nowhere"}
        </DropdownSelect>
        {@render menu()}
      </Dropdown>
    {/snippet}
  </Field>
</Specimen>

<Specimen title="Sizes and states">
  {#each ["sm", "md"] as const as size (size)}
    <Dropdown>
      <DropdownSelect {size} none={!place}>
        {#snippet leading()}
          <Text as="span" level="muted">Place:</Text>
        {/snippet}
        {place ?? "Nowhere"}
      </DropdownSelect>
      {@render menu()}
    </Dropdown>
  {/each}
  <Dropdown>
    <DropdownSelect disabled>Disabled</DropdownSelect>
    {@render menu()}
  </Dropdown>
</Specimen>

<Specimen title="Collapsed">
  {#each [false, true] as collapsed (collapsed)}
    <Dropdown>
      <DropdownSelect
        {collapsed}
        class={collapsed ? "w-9" : "w-56"}
      >
        {#snippet leading()}
          <Avatar name={place ?? "Nowhere"} shape="square" size="xs" />
        {/snippet}
        <VisuallyHidden>Place:</VisuallyHidden>
        {place ?? "Nowhere"}
      </DropdownSelect>
      {@render menu()}
    </Dropdown>
  {/each}
</Specimen>
