<script lang="ts">
import Spinner from "#shared/ui/atoms/Spinner.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Specimen from "../../Specimen.svelte";

const SIZES = ["xs", "sm", "md", "lg"] as const;
</script>

<Specimen title="Sizes">
  {#each SIZES as size (size)}<Spinner {size} label="Loading ({size})" />{/each}
</Specimen>

<Specimen title="Next to its words">
  <Inline><Spinner size="sm" tone="accent" /><Text>Reading the log…</Text></Inline>
</Specimen>
