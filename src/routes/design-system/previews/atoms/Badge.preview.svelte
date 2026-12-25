<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";
import IconClock from "#shared/ui/icons/IconClock.svelte";
import { HUES, TONES } from "#shared/ui/props.ts";
import Specimen from "../../Specimen.svelte";

const VARIANTS = ["tinted", "outline", "solid", "plain"] as const;
</script>

{#each VARIANTS as variant (variant)}
  <Specimen title={variant}>
    {#each TONES as tone (tone)}<Badge {variant} {tone}>{tone}</Badge>{/each}
  </Specimen>
{/each}

<Specimen title="Hues">
  {#each HUES as hue (hue)}<Badge {hue} dot>{hue}</Badge>{/each}
</Specimen>

<Specimen title="Sizes">
  <Badge size="sm">Small</Badge>
  <Badge>Medium</Badge>
  <Badge size="sm" tone="danger" dot>Urgent</Badge>
  <Badge tone="danger" dot>Urgent</Badge>
</Specimen>

<Specimen title="With an icon, or cut">
  <Badge icon={IconClock} title="Made when the workspace was opened">Automatic</Badge>
  <div class="flex w-32">
    <Badge hue="green" dot truncate title="Waiting for the lighthouse">Waiting for the lighthouse</Badge>
  </div>
</Specimen>
