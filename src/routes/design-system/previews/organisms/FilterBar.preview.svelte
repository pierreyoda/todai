<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  {
    keys: "Tab",
    action: "Moves between the search, the filters and those in use",
  },
  { keys: "Escape", action: "In the search, clears its text" },
];
</script>

<script lang="ts">
  import Badge from "#shared/ui/atoms/Badge.svelte";
  import Button from "#shared/ui/atoms/Button.svelte";
  import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
  import IconUsers from "#shared/ui/icons/IconUsers.svelte";
  import Chip from "#shared/ui/molecules/Chip.svelte";
  import SearchField from "#shared/ui/molecules/SearchField.svelte";
  import FilterBar from "#shared/ui/organisms/FilterBar.svelte";
  import Specimen from "../../Specimen.svelte";

  let query = $state("");
  let tags = $state(["Harbor", "Lighthouse"]);
</script>

<Specimen title="With filters in use" stacked>
  <FilterBar
    label="Filter the tickets"
    onClear={tags.length > 0 ? () => (tags = []) : undefined}
  >
    {#snippet search()}
      <SearchField bind:value={query} label="Search tickets" />
    {/snippet}
    {#snippet filters()}
      <Button variant="secondary" size="sm" icon={IconUsers}>Anyone</Button>
    {/snippet}
    {#snippet applied()}
      {#each tags as tag (tag)}
        <Chip
          label={tag}
          color={RGB_COLOR_PRESETS[11].color}
          onRemove={() => (tags = tags.filter((other) => other !== tag))}
        />
      {/each}
    {/snippet}
    {#snippet end()}<Badge tone="warning">Offline</Badge>{/snippet}
  </FilterBar>
</Specimen>

<Specimen title="Only a search" stacked>
  <FilterBar label="Find a note">
    {#snippet search()}<SearchField label="Search notes" />{/snippet}
  </FilterBar>
</Specimen>
