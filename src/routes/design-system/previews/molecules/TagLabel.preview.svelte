<script lang="ts">
import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
import TagLabel from "#shared/ui/molecules/TagLabel.svelte";
import Specimen from "../../Specimen.svelte";

const BLUE = RGB_COLOR_PRESETS[9].color;
const YELLOW = RGB_COLOR_PRESETS[3].color;
const PINK = RGB_COLOR_PRESETS[13].color;
const CHARCOAL = RGB_COLOR_PRESETS[19].color;
const GREEN = RGB_COLOR_PRESETS[5].color;

const TAGS = [
  { name: "Harbor", color: BLUE },
  { name: "Lighthouse", color: YELLOW },
  { name: "Night", color: CHARCOAL },
];
</script>

<Specimen title="Plain">
  {#each TAGS as tag (tag.name)}
    <TagLabel {...tag} />
  {/each}
  <TagLabel name="Muted" color={PINK} level="muted" />
  <TagLabel name="Strong" color={PINK} level="strong" />
  <TagLabel name="Struck" color={PINK} struck />
  <TagLabel name="In a larger size" color={PINK} size="md" />
</Specimen>

<Specimen title="Tinted">
  {#each TAGS as tag (tag.name)}
    <TagLabel {...tag} variant="tinted" />
  {/each}
  <TagLabel
    name="A very long name, cut when it doesn't fit"
    color={GREEN}
    variant="tinted"
    class="w-40"
  />
</Specimen>
