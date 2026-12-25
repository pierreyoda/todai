<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Letters", action: "Types a text" },
  { keys: "Tab", action: "Leaves the field" },
];
</script>

<script lang="ts">
  import Icon from "#shared/ui/atoms/Icon.svelte";
  import IconLink from "#shared/ui/icons/IconLink.svelte";
  import FieldText from "#shared/ui/molecules/FieldText.svelte";
  import Specimen from "../../Specimen.svelte";

  let name = $state("");
</script>

<Specimen title="Variants" stacked>
  <FieldText
    label="Name"
    placeholder="Lighthouse"
    hint="Up to 20 letters"
    required
    bind:value={name}
    error={name.length > 20 ? "Too long" : null}
  />
  <FieldText label="Address" mono value="harbor.example">
    {#snippet leading()}<Icon icon={IconLink} />{/snippet}
  </FieldText>
  <FieldText label="Hidden label" hideLabel placeholder="Its label is hidden" />
  <FieldText label="Disabled" disabled value="Harbor" />
</Specimen>
