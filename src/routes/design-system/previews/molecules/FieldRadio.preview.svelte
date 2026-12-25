<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Enters the group, on the value picked" },
  { keys: "Arrows", action: "Change the value" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import FieldRadio from "#shared/ui/molecules/FieldRadio.svelte";
  import Specimen from "../../Specimen.svelte";

  const boats = [
    { value: "sloop", label: "Sloop" },
    { value: "ketch", label: "Ketch" },
    { value: "yawl", label: "Yawl", disabled: true },
  ];
  const departures = [
    { value: true, label: "Now", description: "With the tide of this morning." },
    { value: false, label: "Later", description: "Once the fog is gone." },
  ];
  let boat = $state("sloop");
  let now = $state(true);
</script>

<Specimen title="Plain" stacked>
  <FieldRadio label="Boat" options={boats} bind:value={boat} />
</Specimen>

<Specimen title="Cards" stacked>
  <FieldRadio
    variant="card"
    label="Departure"
    options={departures}
    bind:value={now}
  />
  <FieldRadio
    variant="card"
    label="Boat and its harbor"
    options={boats}
    bind:value={boat}
  >
    {#snippet trailing(option)}
      <Text as="span" size="small" level="muted">/harbor/{option.value}</Text>
    {/snippet}
  </FieldRadio>
</Specimen>

<Specimen title="States" stacked>
  <FieldRadio
    label="Invalid"
    options={boats}
    value={null}
    required
    error="Pick a boat"
  />
  <FieldRadio label="Disabled" options={boats} value="ketch" disabled />
</Specimen>
