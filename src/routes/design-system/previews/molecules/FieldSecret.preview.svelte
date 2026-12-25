<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Letters", action: "Types the secret" },
  { keys: "Tab, then Enter", action: "Shows or hides it" },
];
</script>

<script lang="ts">
  import FieldSecret from "#shared/ui/molecules/FieldSecret.svelte";
  import Specimen from "../../Specimen.svelte";

  let token = $state("the-tide-is-high");
</script>

<Specimen title="Variants" stacked>
  <FieldSecret label="Token" hint="Kept in the Keychain" bind:value={token} />
  <FieldSecret label="Never shown" revealable={false} value="harbor" />
  <FieldSecret label="Refused" error="Expired" value="harbor" />
</Specimen>
