<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Space", action: "Changes the value" },
];
</script>

<script lang="ts">
  import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Specimen from "../../Specimen.svelte";

  let first = $state(true);
  let second = $state(false);
  let told = $state(0);
</script>

<Specimen title="Shapes and tones">
  <Checkbox aria-label="Square" checked />
  <Checkbox aria-label="Round" shape="round" checked />
  <Checkbox aria-label="Danger" tone="danger" checked />
</Specimen>

<Specimen title="All of some items">
  <Checkbox
    aria-label="All"
    checked={first && second}
    indeterminate={first !== second}
    onchange={(event) => (first = second = event.currentTarget.checked)}
  />
  <Checkbox aria-label="First" bind:checked={first} />
  <Checkbox aria-label="Second" bind:checked={second} />
</Specimen>

<Specimen title="States">
  <Checkbox aria-label="Unchecked" />
  <Checkbox aria-label="Unchecked, round" shape="round" />
  <Checkbox aria-label="Indeterminate" indeterminate />
  <Checkbox aria-label="Invalid" invalid />
  <Checkbox aria-label="Discreet, hidden until it has the focus" discreet />
  <Checkbox aria-label="Discreet, checked" discreet checked />
  <Checkbox aria-label="Disabled" disabled />
  <Checkbox aria-label="Disabled, checked" disabled checked />
  <Checkbox
    aria-label="Tells why"
    aria-disabled="true"
    shape="round"
    checked
    onclick={(event) => {
      event.preventDefault();
      told++;
    }}
  />
  <Text as="span" role="status">Told {told} times</Text>
</Specimen>
