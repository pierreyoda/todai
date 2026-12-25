<script lang="ts">
import IconTile from "#shared/ui/atoms/IconTile.svelte";
import Pressable from "#shared/ui/atoms/Pressable.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import IconTag from "#shared/ui/icons/IconTag.svelte";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";

type TagsEmptyStateProps = {
  onCreate: () => void;
};
const { onCreate }: TagsEmptyStateProps = $props();
</script>

{#snippet illustration()}
  <IconTile icon={IconTag} badge={IconPlus} shape="circle" size="lg" />
{/snippet}

<Card variant="dashed" interactive>
  <Pressable shape="bare" class="w-full" data-card-action onclick={onCreate}>
    <EmptyState
      size="sm"
      {illustration}
      title="Create your first tag"
      hint="Group and filter your tickets"
      class="w-full"
    />
  </Pressable>
</Card>
