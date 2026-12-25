<script lang="ts">
import { notionHue } from "#core/integrations";
import Dot from "#shared/ui/atoms/Dot.svelte";
import VisuallyHidden from "#shared/ui/atoms/VisuallyHidden.svelte";
import DescriptionList from "#shared/ui/molecules/DescriptionList.svelte";
import type { PageValue } from "../model/notionPages";

/** What the page of a chantier tells in Notion, under the names of its columns. */
type PageValuesProps = {
  values: readonly PageValue[];
};
const { values }: PageValuesProps = $props();

const colored = $derived(values.find(({ color }) => color));
const late = $derived(values.find(({ isLate }) => isLate));
</script>

{#snippet coloredValue()}
  {#if colored?.color}
    <Dot hue={notionHue(colored.color)} class="mr-1" />
    {colored.value}
  {/if}
{/snippet}

{#snippet lateValue()}
  {late?.value}
  <VisuallyHidden>(late)</VisuallyHidden>
{/snippet}

<DescriptionList
  orientation="inline"
  items={values.map((it) => ({
    label: it.label,
    value: it === colored ? coloredValue : it === late ? lateValue : it.value,
    tone: it === late ? ("danger" as const) : undefined,
  }))}
/>
