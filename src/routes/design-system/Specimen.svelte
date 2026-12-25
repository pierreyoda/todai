<script lang="ts">
import type { Snippet } from "svelte";
import Heading from "#shared/ui/atoms/Heading.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";

/** A state or a variant of a component, with its name. */
type SpecimenProps = {
  title: string;
  /** For large components: one under the other, on the whole width. */
  stacked?: boolean;
  children: Snippet;
};
const { title, stacked = false, children }: SpecimenProps = $props();
</script>

<Stack as="section" gap="sm">
  <Heading level={3} size="caption">{title}</Heading>
  {#if stacked}
    <Stack gap="md">{@render children()}</Stack>
  {:else}
    <Inline gap="md" wrap>{@render children()}</Inline>
  {/if}
</Stack>
