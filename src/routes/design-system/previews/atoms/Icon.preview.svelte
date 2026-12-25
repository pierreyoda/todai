<script lang="ts">
import Icon from "#shared/ui/atoms/Icon.svelte";
import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
import IconSpinner from "#shared/ui/icons/IconSpinner.svelte";
import { HUES, TONES } from "#shared/ui/props.ts";
import Specimen from "../../Specimen.svelte";

const SIZES = ["xs", "sm", "md", "lg", "xl"] as const;
</script>

<Specimen title="Sizes">
  {#each SIZES as size (size)}<Icon icon={IconCalendar} {size} />{/each}
</Specimen>

<Specimen title="Tones and hues">
  {#each TONES as tone (tone)}<Icon icon={IconCalendar} {tone} label={tone} />{/each}
  {#each HUES as hue (hue)}<Icon icon={IconCalendar} {hue} label={hue} />{/each}
</Specimen>

<Specimen title="In progress"><Icon icon={IconSpinner} size="md" spin /></Specimen>
