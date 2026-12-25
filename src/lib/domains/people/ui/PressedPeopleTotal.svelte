<script lang="ts">
import Text from "#shared/ui/atoms/Text.svelte";
import { describeTotal } from "../model/words";
import type { PeopleFilter } from "../state/peopleFilter.svelte";

/** How far the tickets of those who are pressed are, next to the progress of all of them. */
type PressedPeopleTotalProps = {
  filter: PeopleFilter;
};
const { filter }: PressedPeopleTotalProps = $props();
</script>

{#if filter.isActive && filter.total.names}
  <Text size="control" level="strong" tabular role="status" class="w-full">
    {describeTotal(filter.total)}
  </Text>
{/if}
