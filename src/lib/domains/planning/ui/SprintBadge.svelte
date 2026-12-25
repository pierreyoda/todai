<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";
import type { SprintState } from "../model/sprints";

type SprintBadgeProps = { state: SprintState };
const { state }: SprintBadgeProps = $props();

const LABELS = {
  current: "Current",
  upcoming: "Upcoming",
  ended: "Ended",
} as const;
</script>

<Badge tone={state === "current" ? "accent" : "neutral"} class="shrink-0">
  {LABELS[state]}
</Badge>
