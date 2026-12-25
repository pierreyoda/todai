<script lang="ts">
import ProgressBar from "#shared/ui/atoms/ProgressBar.svelte";
import ProgressBarPart from "#shared/ui/atoms/ProgressBarPart.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import StatusLine from "#shared/ui/molecules/StatusLine.svelte";
import type { Tone } from "#shared/ui/props.ts";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import type { Progress } from "../model/types";
import { completedPercent, type LitShares } from "../model/weights";
import { PROGRESS_FILLS, progressBar } from "./progressItems";
import UnweightedNote from "./UnweightedNote.svelte";

/** How far its tickets are: by weight as a bar and a percentage, then how many are completed, almost done, in progress and cancelled. */
type PlanningProgressProps = {
  progress: Progress;
  /** The bar's. */
  tone?: Tone;
  /** In place of the tone, e.g. the chantier's. */
  color?: string;
  /** What it's about, before the words. */
  label?: string;
  /** What stays bright of each part, if only some of its tickets are shown. */
  lit?: LitShares;
  /** Whether it takes a whole line, with the words under the bar. */
  isLarge?: boolean;
};
const {
  progress,
  tone = "accent",
  color,
  label,
  lit,
  isLarge = false,
}: PlanningProgressProps = $props();

const { count, completedCount, almostDoneCount, startedCount, cancelledCount } =
  $derived(progress);
const size = $derived(isLarge ? "body" : "small");

const facts = $derived([
  ...(label ? [{ text: label, strong: true }] : []),
  ...(count > 0 ? [completed] : cancelledCount === 0 ? ["No tickets"] : []),
  ...(almostDoneCount > 0 ? [almostDone] : []),
  ...(startedCount > 0 ? [started] : []),
  ...(cancelledCount > 0 ? [cancelled] : []),
  ...(isLarge ? [note] : []),
]);
</script>

{#snippet completed()}
  <span>
    <Text as="span" {size} level="strong" weight="medium">
      {completedPercent(progress)}%
    </Text>
    {#if isLarge}
      completed · {completedCount} of {count} {count === 1 ? "ticket" : "tickets"}
    {:else}
      <!-- Shorter: a list has less room -->
      · {completedCount} of {count} completed
    {/if}
  </span>
{/snippet}

{#snippet almostDone()}
  <ProgressBarPart fill={PROGRESS_FILLS.almostDone} {tone} {color} />
  <Text as="span" {size}>{almostDoneCount} almost done</Text>
{/snippet}

{#snippet started()}
  <ProgressBarPart fill={PROGRESS_FILLS.started} {tone} {color} />
  <Text as="span" {size}>{startedCount} in progress</Text>
{/snippet}

{#snippet cancelled()}
  <ProgressBarPart fill={PROGRESS_FILLS.cancelled} tone="neutral" />
  <Text as="span" {size}>{cancelledCount} cancelled</Text>
{/snippet}

{#snippet note()}
  <UnweightedNote {progress} />
{/snippet}

{#snippet smallBar()}
  <!-- Shorter in a narrow list -->
  <ProgressBar
    {...progressBar(progress, lit)}
    {tone}
    {color}
    class="mr-1 w-24 @4xl:w-32"
  />
{/snippet}

{#if isLarge}
  <Stack gap="sm" class="my-1 w-full">
    <ProgressBar {...progressBar(progress, lit)} {tone} {color} size="lg" />
    <StatusLine items={facts} separator="space" size="md" />
  </Stack>
{:else}
  <StatusLine items={facts} separator="space" leading={smallBar} />
{/if}
