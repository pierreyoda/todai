<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Moves between the actions" },
  { keys: "Escape", action: "Clears the selection" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
  import ActionBar from "#shared/ui/organisms/ActionBar.svelte";
  import Stack from "#shared/ui/wrappers/Stack.svelte";
  import Specimen from "../../Specimen.svelte";

  const PLACES = ["Harbor", "Lighthouse", "Pier"];
  let picked = $state<string[]>(["Harbor", "Pier"]);
</script>

<Specimen title="Over a list" stacked>
  <div class="relative min-h-56">
    <Stack gap="sm">
      {#each PLACES as name (name)}
        <FieldCheckbox
          label={name}
          bind:checked={
            () => picked.includes(name),
            (checked) =>
              (picked = checked
                ? [...picked, name]
                : picked.filter((it) => it !== name))
          }
        />
      {/each}
    </Stack>
    {#if picked.length > 0}
      <ActionBar
        label="With the selected places"
        count={picked.length}
        onClear={() => (picked = [])}
      >
        <Button size="sm" variant="secondary">Move</Button>
        <Button size="sm" variant="secondary">Archive</Button>
      </ActionBar>
    {/if}
  </div>
</Specimen>

<Specimen title="Stacked rows" stacked>
  <div class="relative min-h-40">
    {#if picked.length > 0}
      <ActionBar
        label="With the selected places, in rows"
        count={picked.length}
        stacked
        onClear={() => (picked = [])}
      >
        {#snippet detail()}
          <Text as="span" size="control" tone="warning">50 at most</Text>
        {/snippet}
        <Button size="sm" variant="secondary">Status</Button>
        <Button size="sm" variant="secondary">Sprint</Button>
        {#snippet actions()}
          <Button size="sm">Review…</Button>
        {/snippet}
      </ActionBar>
    {/if}
  </div>
</Specimen>
