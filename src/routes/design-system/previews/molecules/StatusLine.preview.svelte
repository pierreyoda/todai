<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import Surface from "#shared/ui/atoms/Surface.svelte";
import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
import IconArrowPath from "#shared/ui/icons/IconArrowPath.svelte";
import IconCheckCircle from "#shared/ui/icons/IconCheckCircle.svelte";
import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
import StatusLine from "#shared/ui/molecules/StatusLine.svelte";
import Specimen from "../../Specimen.svelte";

const BLUE = RGB_COLOR_PRESETS[9].color;

const checkedAt = new Date(Date.now() - 5 * 60 * 1000);
</script>

{#snippet refresh()}
  <Button variant="ghost" size="sm" icon={IconArrowPath}>Refresh</Button>
{/snippet}
{#snippet page()}
  <Link href="#harbor" size="small">Harbor</Link>
{/snippet}

<Specimen title="Counters">
  <StatusLine
    items={[
      { text: "42%", strong: true },
      "5 of 12 completed",
      { text: "2 days late", tone: "danger" },
    ]}
  />
  <StatusLine
    separator="space"
    items={[
      { text: "5 done", tone: "success", dot: true },
      { text: "3 in progress", tone: "info", dot: true },
      { text: "4 to do", dot: true },
      { text: "Harbor", color: BLUE },
      "12 days left",
    ]}
  />
  <StatusLine
    items={[
      { text: "+128", tone: "success", label: "128 lines added" },
      { text: "−96", tone: "danger", label: "96 lines removed" },
      "4 files",
      page,
    ]}
  />
  <StatusLine
    separator="space"
    items={[
      { text: "Tests", tone: "success", icon: IconCheckCircle },
      { text: "Build", tone: "danger", icon: IconExclamationTriangle },
    ]}
  />
</Specimen>

<Specimen title="With a date and actions" stacked>
  <Surface padding="sm">
    <StatusLine
      size="md"
      role="status"
      items={[{ text: "Harbor tickets", strong: true }]}
      updatedAt={checkedAt}
      updatedLabel="Checked"
      actions={refresh}
    />
  </Surface>
  <Surface padding="sm">
    <StatusLine
      size="md"
      icon={IconExclamationTriangle}
      tone="warning"
      items={[
        { text: "Harbor tickets", strong: true },
        { text: "Notion doesn't answer", tone: "warning" },
      ]}
      updatedAt={checkedAt}
      updatedLabel="Last checked"
    />
  </Surface>
  <StatusLine items={["Harbor tickets"]} pendingLabel="Checking…" />
</Specimen>
