<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Show and hide the panel" },
  { keys: "Tab", action: "Goes to its content" },
  { keys: "Escape", action: "Hides it, back to its button" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import Link from "#shared/ui/atoms/Link.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
  import IconLink from "#shared/ui/icons/IconLink.svelte";
  import HoverCard from "#shared/ui/organisms/HoverCard.svelte";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import Stack from "#shared/ui/wrappers/Stack.svelte";
  import Specimen from "../../Specimen.svelte";

  let open = $state(false);
</script>

<Specimen title="A note, with a header and a footer">
  <HoverCard bind:open label="Note of the harbor" header="Note · Harbor">
    {#snippet trigger(attributes)}
      <IconButton
        icon={IconDocumentText}
        label="Note of the harbor"
        size="xs"
        hideTooltip
        {...attributes}
      />
    {/snippet}
    <Stack gap="sm">
      {#each { length: 12 } as _, index (index)}
        <Text>Line {index + 1} of a note that scrolls in its panel.</Text>
      {/each}
    </Stack>
    {#snippet footer()}
      <Inline justify="between">
        <Text size="caption" level="muted">Edited yesterday</Text>
        <Link href="#note" size="small" onclick={() => (open = false)}>
          Open note
        </Link>
      </Inline>
    {/snippet}
  </HoverCard>
</Specimen>

<Specimen title="As wide as its content">
  <HoverCard size="content" label="Links" header="2 links">
    {#snippet trigger(attributes)}
      <Button icon={IconLink} variant="ghost" size="xs" {...attributes}>2</Button>
    {/snippet}
    <Stack gap="xs">
      <Link href="#harbor">Harbor</Link>
      <Link href="#lighthouse">Lighthouse</Link>
    </Stack>
  </HoverCard>
</Specimen>
