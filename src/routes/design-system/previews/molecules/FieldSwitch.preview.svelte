<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Space, Enter", action: "Asks for a change" },
];
</script>

<script lang="ts">
  import FieldSwitch from "#shared/ui/molecules/FieldSwitch.svelte";
  import Specimen from "../../Specimen.svelte";

  let on = $state(false);
</script>

<Specimen title="Variants" stacked>
  <FieldSwitch
    label="Turn the light on"
    checked={on}
    onToggle={(asked) => (on = asked)}
  />
  <FieldSwitch
    label="Sound the horn"
    description="At each hour, while there's fog"
    checked
    onToggle={() => {}}
  />
  <FieldSwitch label="Small" size="sm" checked onToggle={() => {}} />
</Specimen>

<Specimen title="States" stacked>
  <FieldSwitch label="Pending" checked pending onToggle={() => {}} />
  <FieldSwitch label="Refused" error="No power" checked={false} onToggle={() => {}} />
  <FieldSwitch label="Disabled" disabled checked onToggle={() => {}} />
</Specimen>
