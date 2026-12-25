<script lang="ts">
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldSet from "#shared/ui/molecules/FieldSet.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="Group" stacked>
  <FieldSet legend="Crew" hint="At least one of them">
    <FieldCheckbox label="Captain" checked />
    <FieldCheckbox label="Cook" />
  </FieldSet>
  <FieldSet legend="Position" gap="md" error="Out of the map" required>
    <FieldText label="Latitude" value="120" />
    <FieldText label="Longitude" value="0" />
  </FieldSet>
  <FieldSet legend="Disabled" disabled>
    <FieldText label="Name" value="Harbor" />
  </FieldSet>
</Specimen>
