<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab, Shift+Tab", action: "Moves between the pages" },
  { keys: "Enter, Space", action: "Goes to the page" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import Pagination from "#shared/ui/molecules/Pagination.svelte";
  import Specimen from "../../Specimen.svelte";

  let page = $state(1);
</script>

<Specimen title="Many pages">
  <Pagination bind:page total={12} />
  <Text as="span" role="status">Page {page} of 12</Text>
</Specimen>

<Specimen title="A few pages">
  <Pagination page={2} total={3} label="Few pages" />
  <Pagination page={2} total={3} label="Disabled pages" disabled />
</Specimen>
