<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";
import Heading from "#shared/ui/atoms/Heading.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Specimen from "../../Specimen.svelte";

const GAPS = ["none", "xs", "sm", "md", "lg", "xl"] as const;
const POSITIONS = ["start", "center", "end", "between"] as const;
const ALIGNMENTS = ["start", "center", "end", "baseline"] as const;
const WORDS = "Lighthouse Harbor Beacon Tide Anchor Compass".split(" ");
</script>

<Specimen title="Gaps" stacked>
  {#each GAPS as gap (gap)}
    <Inline {gap}>
      <Badge>{gap}</Badge>
      <Badge>{gap}</Badge>
      <Badge>{gap}</Badge>
    </Inline>
  {/each}
</Specimen>

<Specimen title="Positions" stacked>
  {#each POSITIONS as justify (justify)}
    <Inline {justify}>
      <Badge>{justify}</Badge>
      <Badge>{justify}</Badge>
    </Inline>
  {/each}
</Specimen>

<Specimen title="Alignments">
  {#each ALIGNMENTS as align (align)}
    <Inline {align}>
      <Heading level={4} size="heading">Harbor</Heading>
      <Text as="span" size="small">{align}</Text>
    </Inline>
  {/each}
</Specimen>

<Specimen title="On several lines">
  <Inline wrap class="w-56">
    {#each WORDS as word (word)}
      <Badge>{word}</Badge>
    {/each}
  </Inline>
</Specimen>
