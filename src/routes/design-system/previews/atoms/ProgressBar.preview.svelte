<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import ProgressBar from "#shared/ui/atoms/ProgressBar.svelte";
import ProgressBarPart from "#shared/ui/atoms/ProgressBarPart.svelte";
import ProgressBarSpot from "#shared/ui/atoms/ProgressBarSpot.svelte";
import type { ProgressPart } from "#shared/ui/atoms/progress.ts";
import Text from "#shared/ui/atoms/Text.svelte";
import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
import { TONES } from "#shared/ui/props.ts";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Specimen from "../../Specimen.svelte";

/** Chosen by the user. */
const [{ color: COLOR }] = RGB_COLOR_PRESETS.slice(6);
const SIZES = ["sm", "md", "lg"] as const;
const PARTS: ProgressPart[] = [
  { key: "completed", size: 5 },
  { key: "almostDone", size: 2, fill: "soft" },
  { key: "started", size: 3, fill: "striped" },
];
const STATES: ProgressPart[] = [
  { key: "done", size: 6, tone: "success" },
  { key: "inProgress", size: 3, tone: "info" },
];
/** Cancelled, on the same scale. */
const ASIDE: ProgressPart = {
  key: "cancelled",
  size: 3,
  fill: "dotted",
  tone: "neutral",
};
/** One in each part, then one among those left, and one that is out of it. */
const SPOTS = [
  { key: "completed", start: 2, size: 1, total: 5 },
  { key: "almostDone", start: 0, size: 1, total: 2 },
  { key: "started", start: 2, size: 1, total: 3 },
  { key: "left", start: 1, size: 1, total: 4 },
  { key: "cancelled", start: 1, size: 1, total: 3 },
];
let lit = $state(0);
let active = $state<string>();
</script>

<Specimen title="Values" stacked>
  {#each SIZES as size, i (size)}
    <ProgressBar value={i + 1} max={5} {size} label="Tasks done ({size})" />
  {/each}
  <ProgressBar value={0} label="Not started" />
  <ProgressBar value={100} tone="success" label="Finished" />
</Specimen>

<Specimen title="Tones">
  {#each TONES as tone (tone)}<ProgressBar value={60} {tone} class="w-24" />{/each}
</Specimen>

<Specimen title="Parts" stacked>
  <ProgressBar parts={PARTS} max={14} size="lg" label="5 of 14 completed" />
  <ProgressBar parts={PARTS} max={14} color={COLOR} class="w-32" />
  <ProgressBar parts={STATES} max={20} size="sm" />
  <ProgressBar parts={[{ key: "completed", size: 1 }]} max={500} />
</Specimen>

<Specimen title="What's out of it" stacked>
  <ProgressBar parts={PARTS} max={14} aside={ASIDE} size="lg" label="5 of 14 completed, 3 cancelled" />
  <ProgressBar parts={PARTS} max={14} aside={ASIDE} color={COLOR} class="w-32" />
  <ProgressBar parts={STATES} max={20} aside={ASIDE} size="sm" />
  <ProgressBar parts={[]} max={0} aside={ASIDE} label="All cancelled" />
</Specimen>

<Specimen title="Their keys">
  <Inline gap="xs"><ProgressBarPart fill="soft" /><Text size="small">2 almost done</Text></Inline>
  <Inline gap="xs"><ProgressBarPart fill="striped" color={COLOR} /><Text size="small">3 in progress</Text></Inline>
  <Inline gap="xs"><ProgressBarPart fill="dotted" tone="neutral" /><Text size="small">3 cancelled</Text></Inline>
</Specimen>

<Specimen title="A spot, or an active part" stacked>
  <ProgressBar parts={PARTS} max={14} aside={ASIDE} spot={SPOTS[lit]} />
  <ProgressBar parts={PARTS} max={14} aside={ASIDE} color={COLOR} size="lg" spot={SPOTS[lit]} />
  <Inline>
    <Button size="sm" variant="secondary" onclick={() => (lit = (lit + 1) % (SPOTS.length + 1))}>
      Next spot
    </Button>
    <Text size="small" level="muted">Point at the bar below: {active ?? "none"}</Text>
  </Inline>
  <ProgressBar parts={PARTS} max={14} aside={ASIDE} size="lg" hoverable bind:active />
  <div class="relative h-1.5 w-32"><ProgressBarSpot left={40} width={20} color="var(--color-accent)" /></div>
</Specimen>
