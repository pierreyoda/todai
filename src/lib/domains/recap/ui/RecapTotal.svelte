<script lang="ts">
import ProgressBarPart from "#shared/ui/atoms/ProgressBarPart.svelte";
import StatusLine from "#shared/ui/molecules/StatusLine.svelte";
import type { Recap } from "../model/types";
import StatusBar from "./StatusBar.svelte";

/** How far all the tickets of the columns are. */
type RecapTotalProps = {
  total: Recap["total"];
  /** Where the sprint is, e.g. "12 days left". */
  days: string;
};
const { total, days }: RecapTotalProps = $props();
</script>

{#snippet cancelled()}
  <ProgressBarPart fill="dotted" tone="neutral" />
  <span>{total.counts.cancelled} cancelled</span>
{/snippet}

<StatusLine
  size="md"
  separator="space"
  items={[
    {
      key: "done",
      text: `${total.counts.done} done`,
      tone: "success",
      dot: true,
    },
    {
      key: "inProgress",
      text: `${total.counts.inProgress} in progress`,
      tone: "info",
      dot: true,
    },
    { key: "toDo", text: `${total.counts.toDo} to do`, dot: true },
    ...(total.counts.cancelled > 0 ? [cancelled] : []),
    { key: "days", text: days },
  ]}
>
  {#snippet leading()}
    <div class="mr-2 w-56"><StatusBar progress={total.progress} /></div>
  {/snippet}
</StatusLine>
