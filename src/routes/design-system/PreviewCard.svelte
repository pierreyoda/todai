<script lang="ts">
import Heading from "#shared/ui/atoms/Heading.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import Surface from "#shared/ui/atoms/Surface.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import type { Preview } from "./previews";

type PreviewCardProps = {
  name: string;
  load: () => Promise<Preview>;
  /** Its own page, if it's shown among others. */
  href?: string;
};
const { name, load, href }: PreviewCardProps = $props();
</script>

<Surface as="section" padding="lg" data-preview={name}>
  <Stack gap="lg">
    <Heading level={2} size="title">
      {#if href}<Link {href}>{name}</Link>{:else}{name}{/if}
    </Heading>
    {#await load() then { default: Content, keys }}
      <Content />
      {#if keys}
        <Stack as="ul" gap="xs" aria-label="Keys" data-keys>
          {#each keys as { keys: pressed, action } (pressed)}
            <li>
              <Text as="strong" size="small" level="strong">{pressed}</Text>
              <Text as="span" size="small" level="muted">{action}</Text>
            </li>
          {/each}
        </Stack>
      {/if}
      <div data-ready></div>
    {/await}
  </Stack>
</Surface>
