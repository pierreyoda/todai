<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Open and close the panel" },
  { keys: "Tab", action: "Goes to its content" },
  { keys: "Escape", action: "Closes it, back to its button" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconQuestionMarkCircle from "#shared/ui/icons/IconQuestionMarkCircle.svelte";
  import Popover from "#shared/ui/organisms/Popover.svelte";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import Specimen from "../../Specimen.svelte";

  const SIZES = ["sm", "md", "lg", "content"] as const;
  let open = $state(false);
  let anchor = $state<HTMLButtonElement>();
</script>

<Specimen title="Header and footer">
  <Popover header="Lighthouse">
    {#snippet trigger(attributes)}
      <Button variant="secondary" {...attributes}>Details</Button>
    {/snippet}
    <Text>It shows the way to the harbor, also at night.</Text>
    {#snippet footer()}
      <Inline justify="between">
        <Text size="small" level="muted">Updated today</Text>
        <Button size="xs" variant="secondary">Open the page</Button>
      </Inline>
    {/snippet}
  </Popover>
</Specimen>

<Specimen title="Sizes">
  {#each SIZES as size (size)}
    <Popover {size} label="Size {size}" placement="bottom">
      {#snippet trigger(attributes)}
        <Button variant="secondary" size="sm" {...attributes}>{size}</Button>
      {/snippet}
      <Text>A small panel.</Text>
    </Popover>
  {/each}
  <Popover header="Help" placement="right">
    {#snippet trigger(attributes)}
      <IconButton icon={IconQuestionMarkCircle} label="Help" {...attributes} />
    {/snippet}
    <Text>On the right of its button.</Text>
  </Popover>
</Specimen>

<Specimen title="Opened by its parent">
  <Button
    variant="secondary"
    bind:ref={anchor}
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    Open it
  </Button>
  <Popover bind:open {anchor} label="Opened by its parent">
    <Button size="sm" onclick={() => (open = false)}>Done</Button>
  </Popover>
</Specimen>
