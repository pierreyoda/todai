<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Escape", action: "Clears the text, then leaves the field" },
  { keys: "Command F", action: "Goes to the main search of the page" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import SearchField from "#shared/ui/molecules/SearchField.svelte";
  import Specimen from "../../Specimen.svelte";

  let query = $state("");
</script>

<Specimen title="Variants" stacked>
  <SearchField label="Search boats" shortcut bind:value={query} />
  <Text role="status">{query || "Everything"}</Text>
  <SearchField label="Searching" pending value="Harbor" />
  <SearchField label="Small" size="sm" class="w-60" />
  <SearchField label="Disabled" disabled />
</Specimen>
