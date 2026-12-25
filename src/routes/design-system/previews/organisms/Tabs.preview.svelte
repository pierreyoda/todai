<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Goes to the shown tab, then to its content" },
  {
    keys: "Left and right arrows",
    action: "Show the previous or the next tab",
  },
  { keys: "Home, End", action: "Show the first or the last tab" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
  import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
  import FieldText from "#shared/ui/molecules/FieldText.svelte";
  import { tabId, tabPanelId } from "#shared/ui/organisms/tabIds.ts";
  import Tabs from "#shared/ui/organisms/Tabs.svelte";
  import Specimen from "../../Specimen.svelte";

  const TABS = [
    { value: "notes", label: "Notes", icon: IconDocumentText },
    { value: "days", label: "Days", icon: IconCalendar },
    { value: "closed", label: "Closed", disabled: true },
    { value: "boats", label: "Boats" },
  ] as const;
  type Value = (typeof TABS)[number]["value"];
  let value = $state<Value>("notes");
  let kept = $state<Value>("notes");
  let shown = $state<"editor" | "preview">("editor");
  const PANES = ["editor", "preview"] as const;
</script>

<Specimen title="With their contents" stacked>
  <Tabs tabs={TABS} bind:value label="Parts of the harbor">
    {#snippet panel(value)}<Text>The content of {value}</Text>{/snippet}
  </Tabs>
</Specimen>

<Specimen title="Contents that keep their state" stacked>
  <Tabs tabs={TABS} bind:value={kept} size="md" label="Kept parts" keepPanels>
    {#snippet panel(value)}<FieldText label={`Name of the ${value}`} />{/snippet}
  </Tabs>
</Specimen>

<Specimen title="Alone, for contents drawn by the parent" stacked>
  <Tabs
    id="panes"
    tabs={[{ value: "editor", label: "Markdown" }, { value: "preview", label: "Preview" }]}
    bind:value={shown}
    label="Markdown or its preview"
  />
  {#each PANES as pane (pane)}
    <div
      role="tabpanel"
      id={tabPanelId("panes", pane)}
      aria-labelledby={tabId("panes", pane)}
      hidden={pane !== shown}
    >
      <Text>The {pane}</Text>
    </div>
  {/each}
</Specimen>
