<script lang="ts">
import Heading from "#shared/ui/atoms/Heading.svelte";
import Specimen from "../../Specimen.svelte";

const SIZES = ["heading", "title", "control", "caption"] as const;
</script>

<Specimen title="Sizes" stacked>
  {#each SIZES as size (size)}
    <Heading level={4} {size}>{size}</Heading>
  {/each}
</Specimen>

<Specimen title="Cut" stacked>
  <div class="w-64">
    <Heading level={4} size="title" truncate>
      The keeper of the lighthouse of Harbor
    </Heading>
  </div>
</Specimen>
