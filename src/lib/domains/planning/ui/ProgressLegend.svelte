<script lang="ts">
import Text from "#shared/ui/atoms/Text.svelte";
import ChartLegend from "#shared/ui/organisms/charts/ChartLegend.svelte";
import type { Progress } from "../model/types";
import { progressItems } from "./progressItems";
import UnweightedNote from "./UnweightedNote.svelte";

/** The parts of a `ProgressDonut`, in words. */
type ProgressLegendProps = {
  progress: Progress;
  color: string;
  /** Bindable: the highlighted part, if any, as in the donut. */
  active?: string;
};
let { progress, color, active = $bindable() }: ProgressLegendProps = $props();
</script>

<div class="flex flex-wrap items-center gap-x-5">
  {#if progress.count + progress.cancelledCount > 0}
    <ChartLegend
      label="Progress"
      items={progressItems(progress, color)}
      bind:active
    />
    <Text as="span" size="control" level="muted" tabular>
      {progress.count} {progress.count === 1 ? "ticket" : "tickets"}
    </Text>
    <UnweightedNote {progress} />
  {:else}
    <Text as="span" size="control" level="muted">No tickets</Text>
  {/if}
</div>
