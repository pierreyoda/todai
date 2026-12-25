<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter", action: "Opens it, or picks it" },
  { keys: "Delete, Backspace", action: "Removes it, if it can be" },
];
</script>

<script lang="ts">
import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
  import Badge from "#shared/ui/atoms/Badge.svelte";
  import Divider from "#shared/ui/atoms/Divider.svelte";
  import Link from "#shared/ui/atoms/Link.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
  import IconPullRequest from "#shared/ui/icons/IconPullRequest.svelte";
  import Chip from "#shared/ui/molecules/Chip.svelte";
  import Specimen from "../../Specimen.svelte";

const BLUE = RGB_COLOR_PRESETS[9].color;
const YELLOW = RGB_COLOR_PRESETS[3].color;
const PINK = RGB_COLOR_PRESETS[13].color;


  const CHOICES = ["To do", "In progress", "Done"];
  let filters = $state(["Harbor", "Lighthouse", "Assigned to nobody"]);
  let picked = $state("To do");
  let open = $state(false);
</script>

{#snippet merged()}
  <Divider orientation="vertical" class="h-3 self-center" />
  <Badge variant="plain" size="sm" hue="purple">Merged</Badge>
{/snippet}
{#snippet openLink()}
  <Link href="#harbor" size="small">Open</Link>
{/snippet}

<Specimen title="Links">
  <Chip size="sm" icon={IconPullRequest} label="harbor#128" href="#pull" />
  <Chip
    size="sm"
    icon={IconPullRequest}
    label="harbor#96"
    muted
    trailing={merged}
    selected={open}
    aria-expanded={open}
    aria-haspopup="dialog"
    onclick={() => (open = !open)}
  />
  <Chip
    size="sm"
    icon={IconPullRequest}
    label="A very long name that doesn't fit in the room it's given"
    class="w-48"
    href="#long"
  />
</Specimen>

<Specimen title="Filters">
  {#each filters as filter (filter)}
    <Chip
      size="sm"
      label={filter}
      color={filter === "Harbor" ? BLUE : null}
      onRemove={() => (filters = filters.filter((it) => it !== filter))}
    />
  {/each}
  <Chip
    label="Archipelago"
    color={YELLOW}
    onclick={() => (filters = [...filters, "Archipelago"].slice(0, 4))}
    onRemove={() => (filters = [])}
    removeLabel="Remove all"
  />
  <Text as="span" role="status">{filters.length} filters</Text>
</Specimen>

<Specimen title="Choices">
  {#each CHOICES as choice (choice)}
    <Chip
      label={choice}
      detail={choice === "Done" ? "current" : undefined}
      selected={picked === choice}
      aria-pressed={picked === choice}
      onclick={() => (picked = choice)}
    />
  {/each}
  <Chip label="Disabled" disabled onclick={() => {}} />
</Specimen>

<Specimen title="Tones and colors">
  <Chip label="Offline" size="sm" />
  <Chip
    size="sm"
    tone="warning"
    icon={IconExclamationTriangle}
    label="GitHub: signed out"
    href="#settings"
  />
  <Chip size="sm" tone="danger" label="Refused" />
  <Chip
    label="Lighthouse"
    color={PINK}
    detail="Two people"
    trailing={openLink}
    onRemove={() => {}}
    removeLabel="Clear"
  />
</Specimen>
