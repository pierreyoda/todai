<script lang="ts">
import { type Progress, progressParts } from "#domains/planning";
import ProgressBar from "#shared/ui/atoms/ProgressBar.svelte";

/** A bar of the tickets by status, by weight: done, in progress, then to do. Words next to it tell the same. */
type StatusBarProps = {
  progress: Progress;
};
const { progress }: StatusBarProps = $props();

const shares = $derived.by(() => {
  const shares = { completed: 0, almostDone: 0, started: 0, left: 0 };
  for (const { state, share } of progressParts(progress)) shares[state] = share;
  return shares;
});
</script>

<ProgressBar
  size="sm"
  max={100}
  parts={[
    { key: "done", size: shares.completed, tone: "success" },
    {
      key: "inProgress",
      size: shares.almostDone + shares.started,
      tone: "info",
    },
  ]}
/>
