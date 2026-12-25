<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Up and down arrows", action: "Move between the items in view" },
  { keys: "Right arrow", action: "Opens the item, then goes in it" },
  { keys: "Left arrow", action: "Closes the item, or goes to its parent" },
  { keys: "Home, End", action: "Go to the first or the last item" },
  { keys: "Enter, Space", action: "Selects the item" },
  { keys: "A letter", action: "Goes to the next item that starts with it" },
];
</script>

<script lang="ts">
  import Dot from "#shared/ui/atoms/Dot.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import type { TreeNode } from "#shared/ui/organisms/tree.ts";
  import TreeList from "#shared/ui/organisms/TreeList.svelte";
  import Specimen from "../../Specimen.svelte";

  type Place = { boats?: number };
  const items: TreeNode<Place>[] = [
    {
      id: "harbor",
      label: "Harbor",
      children: [
        { id: "crane", label: "Crane" },
        {
          id: "dock",
          label: "Dock",
          boats: 3,
          children: [{ id: "rope", label: "Rope" }],
        },
      ],
    },
    { id: "lighthouse", label: "Lighthouse", boats: 1 },
  ];
  let expanded = $state<readonly string[]>(["harbor"]);
  let selected = $state<string | null>("crane");
</script>

<Specimen title="Selects an item" stacked>
  <TreeList
    {items}
    bind:expanded
    bind:selected
    onSelect={() => {}}
    label="Places"
    class="max-w-sm"
  >
    {#snippet leading()}<Dot tone="info" />{/snippet}
    {#snippet trailing({ boats })}{#if boats}{boats} boats{/if}{/snippet}
  </TreeList>
  <Text role="status">Selected: {selected}</Text>
</Specimen>

<Specimen title="Only opens and closes" stacked>
  <TreeList {items} label="More places" class="max-w-sm" />
</Specimen>
