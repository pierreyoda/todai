<script lang="ts">
import ProgressRing from "#shared/ui/atoms/ProgressRing.svelte";
import type { ProgressPart } from "#shared/ui/atoms/progress.ts";
import { TONES } from "#shared/ui/props.ts";
import Specimen from "../../Specimen.svelte";

const PARTS: readonly ProgressPart[] = [
  { key: "done", size: 30 },
  { key: "almost", size: 15, fill: "soft" },
  { key: "started", size: 30, fill: "striped" },
];
const SIZES = ["xs", "sm", "md", "lg", "xl"] as const;
</script>

<Specimen title="Values">
  {#each [0, 1, 2, 3, 4] as value (value)}
    <ProgressRing {value} max={4} size="lg" label="{value} of 4 tasks" />
  {/each}
</Specimen>

<Specimen title="Tones">
  {#each TONES as tone (tone)}<ProgressRing value={60} {tone} />{/each}
</Specimen>

<Specimen title="Parts, alone and with what's out of them">
  {#each SIZES as size (size)}
    <ProgressRing parts={PARTS} {size} label="30% completed, some almost done or in progress" />
  {/each}
  {#each SIZES as size (size)}<ProgressRing parts={PARTS} ghost={25} {size} />{/each}
</Specimen>

<Specimen title="What's out of it">
  {#each SIZES as size (size)}
    <ProgressRing value={60} ghost={25} {size} label="60% completed, some cancelled" />
  {/each}
  {#each [5, 50, 100] as ghost (ghost)}<ProgressRing value={60} {ghost} size="lg" />{/each}
</Specimen>

<Specimen title="Segments, in each size">
  {#each SIZES as size (size)}
    <ProgressRing
      {size}
      label="8 of 11 checks passed, 1 failed, 2 running"
      segments={[
        { value: 8, tone: "success" },
        { value: 1, tone: "danger" },
        { value: 2, tone: "warning" },
      ]}
    />
  {/each}
</Specimen>
