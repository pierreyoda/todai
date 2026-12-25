<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Arrows", action: "Scroll the page, if it has no control" },
];
</script>

<script lang="ts">
  import Surface from "#shared/ui/atoms/Surface.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Center from "#shared/ui/wrappers/Center.svelte";
  import Page from "#shared/ui/wrappers/Page.svelte";
  import PageHeader from "#shared/ui/wrappers/PageHeader.svelte";
  import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
  import Stack from "#shared/ui/wrappers/Stack.svelte";
  import Specimen from "../../Specimen.svelte";

  const WIDTHS = ["sm", "md", "full"] as const;
  const LINES = Array.from({ length: 12 }, (_, i) => i + 1);
</script>

{#snippet lines()}
  <Stack>
    {#each LINES as line (line)}
      <Text>Line {line}</Text>
    {/each}
  </Stack>
{/snippet}

{#each WIDTHS as width (width)}
  <Specimen title="Scrolls as a whole: {width}" stacked>
    <Surface class="flex h-56">
      <Page {width} label="Page {width}">
        <PageHeader title="Harbor" subtitle="Its content is in the middle" />
        {@render lines()}
      </Page>
    </Surface>
  </Specimen>
{/each}

<Specimen title="Its content scrolls on its own" stacked>
  <Surface class="flex h-56">
    <Page scroll={false} padding="none" gap="none">
      <PageHeader title="Lighthouse" divided />
      <ScrollArea label="Lines" padding="xl" class="flex-1">
        {@render lines()}
      </ScrollArea>
    </Page>
  </Surface>
</Specimen>

<Specimen title="Something in the middle" stacked>
  <Surface class="flex h-56">
    <Page>
      <Center fill><Text level="muted">Loading the page…</Text></Center>
    </Page>
  </Surface>
</Specimen>
