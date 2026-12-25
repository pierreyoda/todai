<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Stays in the modal" },
  { keys: "Enter", action: "In a text field, sends the form" },
  { keys: "Escape", action: "Closes it, back to its button" },
];
</script>

<script lang="ts">
  import Badge from "#shared/ui/atoms/Badge.svelte";
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import DropdownItem from "#shared/ui/molecules/DropdownItem.svelte";
  import DropdownSelect from "#shared/ui/molecules/DropdownSelect.svelte";
  import FieldText from "#shared/ui/molecules/FieldText.svelte";
  import Dropdown from "#shared/ui/organisms/Dropdown.svelte";
  import DropdownMenu from "#shared/ui/organisms/DropdownMenu.svelte";
  import Modal from "#shared/ui/organisms/Modal.svelte";
  import Specimen from "../../Specimen.svelte";

  const SIZES = ["sm", "md", "lg", "xl"] as const;
  let size = $state<(typeof SIZES)[number]>("md");
  let showSize = $state(false);
  let showForm = $state(false);
  let showLong = $state(false);
  let showAsking = $state(false);
  let name = $state("Harbor");
  let saved = $state("nothing");
  let asked = $state(0);
</script>

<Specimen title="Sizes">
  {#each SIZES as value (value)}
    <Button
      variant="secondary"
      onclick={() => {
        size = value;
        showSize = true;
      }}
    >
      {value}
    </Button>
  {/each}
</Specimen>

<Specimen title="Content">
  <Button variant="secondary" onclick={() => (showForm = true)}>A form</Button>
  <Button variant="secondary" onclick={() => (showLong = true)}>
    A long content
  </Button>
  <Button variant="secondary" onclick={() => (showAsking = true)}>
    Asked before closing
  </Button>
  <Text as="span" role="status">Saved: {saved}, asked {asked} times</Text>
</Specimen>

<Modal title="Size {size}" {size} bind:show={showSize}>
  <Text>The lighthouse shows the way to the harbor.</Text>
</Modal>

<Modal
  title="Edit the harbor"
  bind:show={showForm}
  onSubmit={() => {
    saved = name;
    showForm = false;
  }}
>
  {#snippet header()}
    <Badge tone="info">Draft</Badge>
  {/snippet}
  <FieldText label="Name" bind:value={name} />
  <Dropdown>
    <DropdownSelect class="self-start">A menu</DropdownSelect>
    <DropdownMenu>
      <DropdownItem>Lighthouse</DropdownItem>
    </DropdownMenu>
  </Dropdown>
  {#snippet actions()}
    <Button variant="ghost" class="mr-auto">Reset</Button>
    <Button variant="secondary" onclick={() => (showForm = false)}>
      Cancel
    </Button>
    <Button type="submit">Save</Button>
  {/snippet}
</Modal>

<Modal title="A long story" bind:show={showLong}>
  {#each { length: 40 } as _, index (index)}
    <Text>Day {index + 1}: the lighthouse shows the way to the harbor.</Text>
  {/each}
  {#snippet actions()}
    <Button onclick={() => (showLong = false)}>Close the book</Button>
  {/snippet}
</Modal>

<Modal
  title="Not saved yet"
  bind:show={showAsking}
  onCloseRequest={() => {
    asked++;
    return asked > 1;
  }}
>
  <Text>It only closes the second time.</Text>
</Modal>
