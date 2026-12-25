<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import Specimen from "../../Specimen.svelte";

const GAPS = ["none", "xs", "sm", "md", "lg", "xl"] as const;
const ALIGNMENTS = ["start", "center", "end", "stretch"] as const;
</script>

<Specimen title="Gaps">
  {#each GAPS as gap (gap)}
    <Stack {gap}>
      <Badge>{gap}</Badge>
      <Badge>{gap}</Badge>
      <Badge>{gap}</Badge>
    </Stack>
  {/each}
</Specimen>

<Specimen title="Alignments">
  {#each ALIGNMENTS as align (align)}
    <Stack {align} class="w-40">
      <Badge>{align}</Badge>
      <Badge>A longer one</Badge>
    </Stack>
  {/each}
</Specimen>
