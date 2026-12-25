<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Space, Enter", action: "Asks for a change" },
];
</script>

<script lang="ts">
  import Switch from "#shared/ui/atoms/Switch.svelte";
  import Specimen from "../../Specimen.svelte";

  let on = $state(false);
</script>

<Specimen title="Sizes">
  <Switch checked={on} onToggle={(asked) => (on = asked)} aria-label="Medium" />
  <Switch
    size="sm"
    checked={!on}
    onToggle={(asked) => (on = !asked)}
    aria-label="Small"
  />
</Specimen>

<Specimen title="States">
  <Switch checked pending onToggle={() => {}} aria-label="Pending, on" />
  <Switch checked={false} pending onToggle={() => {}} aria-label="Pending, off" />
  <Switch checked disabled onToggle={() => {}} aria-label="Disabled, on" />
  <Switch checked={false} disabled onToggle={() => {}} aria-label="Disabled, off" />
</Specimen>
