<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [{ keys: "Enter", action: "Opens the link" }];
</script>

<script lang="ts">
  import Link from "#shared/ui/atoms/Link.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Specimen from "../../Specimen.svelte";

  const SIZES = ["caption", "small", "body", "control"] as const;
</script>

<Specimen title="In a text">
  <Text>
    The log is in <Link href="#harbor">Harbor</Link>, or
    <Link href="https://example.com" external>on its site</Link>.
  </Text>
</Specimen>

<Specimen title="Neutral">
  <Text level="muted"><Link href="#lighthouse" tone="neutral">Lighthouse</Link></Text>
</Specimen>

<Specimen title="Sizes">
  {#each SIZES as size (size)}
    <Link href="#{size}" {size}>{size}</Link>
  {/each}
</Specimen>

<Specimen title="Cut">
  <Text class="w-56">
    See <Link href="#log" truncate class="max-w-44">the log of all the boats of the harbor</Link>
  </Text>
</Specimen>
