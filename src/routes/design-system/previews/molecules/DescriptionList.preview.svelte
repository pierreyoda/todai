<script lang="ts">
import Badge from "#shared/ui/atoms/Badge.svelte";
import Code from "#shared/ui/atoms/Code.svelte";
import Surface from "#shared/ui/atoms/Surface.svelte";
import DescriptionList from "#shared/ui/molecules/DescriptionList.svelte";
import Specimen from "../../Specimen.svelte";

const items = [
  { label: "Last pull", value: "Today, 14:32" },
  { label: "To push", value: "3 changed items" },
  { label: "In review", value: state },
  { label: "Due", value: "Yesterday (late)", tone: "danger" },
] as const;
</script>

{#snippet state()}
  <Badge size="sm" tone="success" dot>Approved</Badge>
{/snippet}
{#snippet bold()}
  <Code>**bold**</Code>
{/snippet}

<Specimen title="Horizontal" stacked>
  <DescriptionList {items} />
  <DescriptionList {items} labelWidth="md" />
</Specimen>

<Specimen title="Divided, in a popover">
  <Surface level="overlay" class="w-80">
    <DescriptionList {items} divided labelWidth="sm" />
  </Surface>
</Specimen>

<Specimen title="Vertical">
  <DescriptionList {items} orientation="vertical" />
</Specimen>

<Specimen title="Inline">
  <DescriptionList {items} orientation="inline" />
</Specimen>

<Specimen title="Technical">
  <DescriptionList
    mono
    items={[
      { label: "Database", value: "/home/harbor/data/todai.sqlite" },
      { label: "Branch", value: "harbor/lighthouse" },
    ]}
  />
  <DescriptionList items={[{ key: "bold", label: bold, value: "Bold text" }]} />
</Specimen>
