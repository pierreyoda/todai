<script lang="ts">
import type { Progress } from "../model/types";
import type { LitShares } from "../model/weights";
import PlanningProgress from "./PlanningProgress.svelte";

/** The progress of a sprint or of a chantier, in their lists. */
type ItemProgressProps = {
  progress: Progress;
  /** Of the chantier. */
  color?: string;
  /** What stays bright of each part, if some people are pressed. */
  lit?: LitShares;
};
const { progress, color, lit }: ItemProgressProps = $props();
</script>

<!-- As wide for all, so that the bars line up, with room for hundreds of tickets on two lines -->
<div class="w-72 shrink-0 @3xl:w-84 @4xl:w-96">
  <PlanningProgress {progress} {color} {lit} />
</div>
