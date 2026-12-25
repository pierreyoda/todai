<script lang="ts">
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Input from "#shared/ui/atoms/Input.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Field from "#shared/ui/molecules/Field.svelte";
import FieldNotes from "#shared/ui/molecules/FieldNotes.svelte";
import FieldOption from "#shared/ui/molecules/FieldOption.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="Around a control" stacked>
  <Field label="Name" hint="Shown to the whole crew" required>
    {#snippet children(control)}<Input {...control} />{/snippet}
  </Field>
  <Field label="Harbor" error="There is no such harbor" hint="Where it sails from">
    {#snippet children(control)}<Input {...control} value="Atlantis" />{/snippet}
  </Field>
  <Field label="On the same line" orientation="horizontal" hint="With a hint">
    {#snippet children(control)}<Input {...control} />{/snippet}
  </Field>
</Specimen>

<Specimen title="With the control first" stacked>
  <FieldOption label="Lights on" description="From sunset to sunrise">
    {#snippet children(control)}<Checkbox {...control} />{/snippet}
  </FieldOption>
</Specimen>

<Specimen title="Hint and error alone" stacked>
  <FieldNotes id="notes" hint="A hint" error="An error" />
  <Text aria-describedby="notes">What they describe</Text>
</Specimen>
