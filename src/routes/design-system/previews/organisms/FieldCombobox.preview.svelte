<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Letters", action: "Search" },
  { keys: "Down arrow, Up arrow", action: "Open the list, and move in it" },
  { keys: "Enter", action: "Picks the option" },
  { keys: "Escape", action: "Closes the list, and drops what's typed" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import FieldCombobox from "#shared/ui/organisms/FieldCombobox.svelte";
  import Modal from "#shared/ui/organisms/Modal.svelte";
  import Specimen from "../../Specimen.svelte";

  const PLACES = [
    { value: "harbor", label: "Harbor", detail: "South" },
    { value: "lighthouse", label: "Lighthouse", detail: "West" },
    { value: "jetty", label: "Jetée", detail: "North" },
    { value: "island", label: "Island", disabled: true },
    ...Array.from({ length: 20 }, (_, index) => ({
      value: `buoy-${index + 1}`,
      label: `Buoy ${index + 1}`,
    })),
  ];
  let place = $state<string | null>("lighthouse");
  let boat = $state<string | null>(null);
  let found = $state<string | null>("harbor");
  let typed = $state("");
  let show = $state(false);

  const results = $derived(
    PLACES.filter(
      ({ value, label }) =>
        value === found || label.toLowerCase().includes(typed.toLowerCase()),
    ),
  );
</script>

<Specimen title="Values" stacked>
  <FieldCombobox
    label="Place"
    options={PLACES}
    bind:value={place}
    hint="Where it takes place"
  />
  <FieldCombobox
    label="Boat"
    placeholder="Search or create"
    options={[{ value: "Gull", label: "Gull", color: "var(--color-hue-blue)" }]}
    creatable
    bind:value={boat}
  />
  <Text role="status">Place: {place ?? "none"}, boat: {boat ?? "none"}</Text>
</Specimen>

<Specimen title="Searched by its parent, and states" stacked>
  <FieldCombobox
    label="Searched"
    options={results}
    searching={typed.length === 1}
    onSearch={(text) => (typed = text)}
    bind:value={found}
  />
  <FieldCombobox
    label="With an error"
    error="Pick a place"
    required
    options={PLACES}
    value={null}
  />
  <FieldCombobox label="Disabled" disabled options={PLACES} value="harbor" />
</Specimen>

<Specimen title="In a modal">
  <Button variant="secondary" onclick={() => (show = true)}>Open</Button>
</Specimen>

<Modal title="Move the boat" size="sm" bind:show>
  <FieldCombobox label="To" options={PLACES} bind:value={place} />
</Modal>
