<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Space, Up, Down", action: "Opens the menu of the system, on macOS" },
  { keys: "Letters", action: "Go to the option that starts with them" },
];
</script>

<script lang="ts">
  import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
  import Specimen from "../../Specimen.svelte";

  const options = [
    { value: "sloop", label: "Sloop" },
    { value: "ketch", label: "Ketch" },
  ];
  let boat = $state<string | null>(null);
</script>

<Specimen title="Variants" stacked>
  <FieldSelect
    label="Boat"
    placeholder="Pick a boat…"
    hint="The one that sails today"
    {options}
    bind:value={boat}
  />
  <FieldSelect label="Broken" error="It leaks" {options} value="sloop" />
  <FieldSelect
    label="On the same line"
    orientation="horizontal"
    {options}
    value="ketch"
  />
  <FieldSelect label="Disabled" disabled {options} value="ketch" />
</Specimen>
