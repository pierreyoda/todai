<script lang="ts">
import IconTile from "#shared/ui/atoms/IconTile.svelte";
import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import IconTag from "#shared/ui/icons/IconTag.svelte";
import { TONES } from "#shared/ui/props.ts";
import Specimen from "../../Specimen.svelte";

const SIZES = ["xs", "sm", "md", "lg"] as const;
</script>

<Specimen title="Tones">
  {#each TONES as tone (tone)}<IconTile icon={IconCalendar} {tone} />{/each}
</Specimen>

<Specimen title="Circles">
  {#each TONES as tone (tone)}<IconTile icon={IconTag} shape="circle" {tone} />{/each}
</Specimen>

<Specimen title="Sizes">
  {#each SIZES as size (size)}
    <IconTile icon={IconTag} {size} label={size} />
    <IconTile icon={IconTag} {size} shape="circle" tone="accent" />
  {/each}
</Specimen>

<Specimen title="With a badge">
  <IconTile icon={IconTag} badge={IconPlus} shape="circle" size="lg" />
</Specimen>
