<script lang="ts">
import Heading from "#shared/ui/atoms/Heading.svelte";
import SegmentedControl from "#shared/ui/molecules/SegmentedControl.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { page } from "$app/state";
import PreviewCard from "./PreviewCard.svelte";
import { previews } from "./previews";
import Tokens from "./Tokens.svelte";

/*
 * The tokens and the shared components, in all their states: only in development.
 * `?only=atoms/Button` shows a single component, for the tests.
 */
const only = $derived(page.url.searchParams.get("only"));
const shown = $derived(
  Object.entries(previews).filter(([name]) => !only || name === only),
);

const THEMES = [
  { value: "dark", label: "Dark" },
  { value: "light", label: "Light" },
] as const;
let theme = $state<(typeof THEMES)[number]["value"]>("dark");
$effect(() => {
  if (!only) document.documentElement.dataset.theme = theme;
});
</script>

<svelte:head><title>Design system</title></svelte:head>

<main class="h-full overflow-y-auto">
  <Stack gap="xl" class="m-6">
    <Inline justify="between">
      <Heading level={1}>Design system</Heading>
      {#if !only}
        <SegmentedControl
          label="Theme"
          options={THEMES}
          value={theme}
          onPick={(value) => (theme = value)}
        />
      {/if}
    </Inline>
    {#if !only}
      <Tokens />
    {/if}
    {#each shown as [name, load] (name)}
      <PreviewCard {name} {load} />
    {/each}
  </Stack>
</main>
