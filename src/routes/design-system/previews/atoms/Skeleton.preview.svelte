<script lang="ts">
import Skeleton from "#shared/ui/atoms/Skeleton.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="A list" stacked>
  <Stack class="w-56">
    {#each [70, 45, 60] as width (width)}
      <Inline><Skeleton shape="dot" /><Skeleton {width} /></Inline>
    {/each}
  </Stack>
</Specimen>

<Specimen title="Blocks">
  <Skeleton shape="block" class="w-40" />
  <Skeleton shape="block" class="h-24 w-24" />
  <Skeleton class="w-13" />
  <Skeleton shape="block" still class="w-40" />
</Specimen>
