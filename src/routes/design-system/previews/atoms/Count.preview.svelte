<script lang="ts">
import Count from "#shared/ui/atoms/Count.svelte";
import { TONES } from "#shared/ui/props.ts";
import Specimen from "../../Specimen.svelte";

const LEVELS = ["muted", "default", "strong"] as const;
</script>

<Specimen title="Plain">
  {#each LEVELS as level, i (level)}<Count value={i + 8} {level} />{/each}
  {#each TONES as tone, i (tone)}<Count value={i} {tone} />{/each}
</Specimen>

<Specimen title="Tinted">
  {#each TONES as tone, i (tone)}
    <Count variant="tinted" value={(i + 1) * 5} {tone} />
  {/each}
</Specimen>

<Specimen title="Limited, and in words for screen readers">
  <Count variant="tinted" value={128} max={99} label="128 open tickets" />
</Specimen>
