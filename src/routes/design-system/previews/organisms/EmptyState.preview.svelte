<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import Skeleton from "#shared/ui/atoms/Skeleton.svelte";
import Surface from "#shared/ui/atoms/Surface.svelte";
import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
import IconArchiveBox from "#shared/ui/icons/IconArchiveBox.svelte";
import IconMagnifyingGlass from "#shared/ui/icons/IconMagnifyingGlass.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import IconTag from "#shared/ui/icons/IconTag.svelte";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Specimen from "../../Specimen.svelte";

const YELLOW = RGB_COLOR_PRESETS[3].color;
</script>

{#snippet clear()}
  <Button variant="secondary">Show all tickets</Button>
{/snippet}
{#snippet choose()}
  <Button>Choose people</Button>
{/snippet}
{#snippet columns()}
  <Inline gap="md">
    <Skeleton shape="block" class="h-24 w-20" />
    <Skeleton shape="block" class="h-24 w-20" />
    <Skeleton shape="block" class="h-24 w-20" />
  </Inline>
{/snippet}

<Specimen title="A screen" stacked>
  <EmptyState
    icon={IconSun}
    turning
    level={4}
    title="A fresh, clear day"
    hint="Nothing planned yet: add your first ticket above."
  />
  <EmptyState
    icon={IconTag}
    color={YELLOW}
    level={4}
    title="No tickets tagged Harbor"
    hint="Other tickets are planned today, just not with this tag."
    actions={clear}
  />
  <EmptyState
    icon={IconMagnifyingGlass}
    tone="neutral"
    level={4}
    title="No tickets match “lamp”"
    hint="Searched in the titles and the descriptions."
  />
  <EmptyState
    illustration={columns}
    level={4}
    title="Who is in your team?"
    hint="Choose people, and see here who works on what."
    actions={choose}
  />
</Specimen>

<Specimen title="A list" stacked>
  <Surface padding="lg">
    <EmptyState
      size="sm"
      icon={IconArchiveBox}
      title="No backups yet"
      hint="Backups are copies of the tickets, kept in the data folder."
    />
  </Surface>
  <EmptyState size="sm" title="Nothing here" />
</Specimen>
