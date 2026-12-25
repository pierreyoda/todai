<script lang="ts">
import Text from "#shared/ui/atoms/Text.svelte";
import type { Progress } from "../model/types";
import { describeUnweighted } from "../model/weights";

/** What the tickets without a weight count as in a progress, if it matters. */
type UnweightedNoteProps = {
  progress: Progress;
};
const { progress }: UnweightedNoteProps = $props();

const text = $derived(describeUnweighted(progress));
</script>

{#if text}
  <Text
    as="span"
    size="small"
    level="muted"
    tabular
    title="The median weight of the other ones here"
  >
    {text}
  </Text>
{/if}
