<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Opens and closes the part" },
];
</script>

<script lang="ts">
import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
  import Button from "#shared/ui/atoms/Button.svelte";
  import Dot from "#shared/ui/atoms/Dot.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconPlus from "#shared/ui/icons/IconPlus.svelte";
  import Collapse from "#shared/ui/molecules/Collapse.svelte";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import Specimen from "../../Specimen.svelte";

const BLUE = RGB_COLOR_PRESETS[9].color;

</script>

{#snippet add()}
  <IconButton size="xs" icon={IconPlus} label="Add a tag" />
{/snippet}
{#snippet named()}
  <Inline><Dot color={BLUE} /> Harbor</Inline>
{/snippet}
{#snippet count()}
  <Dot tone="success" /> 3 of 5 completed
{/snippet}

<Specimen title="Sizes" stacked>
  <Collapse heading="This week" summary="4 tickets" level={3} open>
    <Text class="mx-8 my-1">What's in it, with <Button size="xs" variant="secondary">an action</Button></Text>
  </Collapse>
  <Collapse heading="Tags" size="caption" level={3} actions={add}>
    <Text class="mx-8 my-1">Three tags</Text>
  </Collapse>
  <Collapse heading="2 finished chantiers" size="small">
    <Text class="mx-8 my-1">Harbor, Lighthouse</Text>
  </Collapse>
</Specimen>

<Specimen title="With some markup" stacked>
  <Collapse heading={named} summary={count}>
    <Text class="mx-8 my-1">Its tickets</Text>
  </Collapse>
</Specimen>
