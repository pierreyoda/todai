<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter", action: "Opens the row, if it's a link or a button" },
  { keys: "Space", action: "Presses the row, or changes its checkbox" },
  { keys: "Tab", action: "Goes to the row, then to its actions" },
];
</script>

<script lang="ts">
  import Badge from "#shared/ui/atoms/Badge.svelte";
  import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
  import Dot from "#shared/ui/atoms/Dot.svelte";
  import Icon from "#shared/ui/atoms/Icon.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
  import IconGripVertical from "#shared/ui/icons/IconGripVertical.svelte";
  import IconLink from "#shared/ui/icons/IconLink.svelte";
  import IconPencilSquare from "#shared/ui/icons/IconPencilSquare.svelte";
  import IconSun from "#shared/ui/icons/IconSun.svelte";
  import IconXMark from "#shared/ui/icons/IconXMark.svelte";
  import ListItem from "#shared/ui/molecules/ListItem.svelte";
  import TagLabel from "#shared/ui/molecules/TagLabel.svelte";
  import List from "#shared/ui/organisms/List.svelte";
  import Specimen from "../../Specimen.svelte";

  const { color: COLOR } = RGB_COLOR_PRESETS[11];
  const LONG =
    "Replace the lamp of the lighthouse before the first storms of the autumn, then check that the boats see it from the other side of the bay";
  let opened = $state(0);
  let edited = $state(0);
  let picked = $state([true, false]);
</script>

{#snippet harborTag()}
  <TagLabel name="Harbor" color={COLOR} />
{/snippet}
{#snippet actions()}
  <IconButton
    size="xs"
    icon={IconPencilSquare}
    label="Edit"
    onclick={() => edited++}
  />
  <IconButton size="xs" icon={IconSun} label="Move to today" />
{/snippet}
{#snippet completed()}
  <Checkbox shape="round" aria-label="Completed" />
{/snippet}
{#snippet completedOn()}
  <Checkbox shape="round" checked aria-label="Completed" />
{/snippet}
{#snippet dot()}<Dot color={COLOR} />{/snippet}
{#snippet link()}<Icon icon={IconLink} />{/snippet}

<Specimen title="Rows" stacked>
  <List label="Rows">
    <ListItem size="xs" title="Oil the hinges, in a card" leading={dot} />
    <ListItem size="sm" title="Paint the boat" leading={completed} trailing={harborTag} {actions} />
    <ListItem size="sm" title="Repair the net" leading={completedOn} struck trailing={harborTag} {actions} />
    <ListItem size="sm" title="Light the lamp" leading={completed} color={COLOR} trailing={harborTag} {actions} />
    <ListItem size="sm" title={LONG} leading={completed} trailing={harborTag} {actions} />
    <ListItem
      size="sm"
      title="Clean the lens"
      detail="…with a soft cloth, never with water…"
      leading={completed}
      trailing={harborTag}
      {actions}
    />
  </List>
</Specimen>

<Specimen title="Pressed as a whole" stacked>
  <List label="Pressed as a whole">
    <ListItem title="A link" leading={dot} href="#harbor" trailing="3 of 8 tickets" />
    <ListItem title="A button" detail="Opened as a whole, apart from its actions" onclick={() => opened++} {actions} />
    <ListItem title="Selected" selected onclick={() => opened++} />
    <ListItem title="Disabled" disabled onclick={() => opened++} />
  </List>
  <Text role="status">Opened {opened} times, edited {edited} times</Text>
</Specimen>

<Specimen title="The label of a checkbox" stacked>
  <List label="Choices" framed divided>
    {#each ["Lighthouse", "Harbor"] as name, index (name)}
      <ListItem
        title={name}
        detail={index === 0 ? "Its day changes" : undefined}
        for={`pick-${index}`}
        trailing={index === 0 ? "12" : "4"}
      >
        {#snippet leading()}
          <Checkbox id={`pick-${index}`} bind:checked={picked[index]} />
        {/snippet}
      </ListItem>
    {/each}
    <ListItem title="Already there" for="pick-disabled" disabled>
      {#snippet leading()}
        <Checkbox id="pick-disabled" disabled checked />
      {/snippet}
    </ListItem>
  </List>
</Specimen>

<Specimen title="Cards" stacked>
  <List label="Cards" gap="sm">
    <ListItem variant="card" size="lg" title="Harbor" leading={dot} href="#harbor" trailing="8 tickets" />
    <ListItem variant="card" size="lg" title="Selected" selected leading={dot} href="#harbor" />
    <ListItem variant="card" title={LONG} truncate={false} leading={completed} showActions {actions}>
      {#snippet marks()}<Badge size="sm" tone="danger">Urgent</Badge>{/snippet}
      {#snippet detail()}<TagLabel name="Harbor" color={COLOR} />{/snippet}
      {#snippet trailing()}<Badge size="sm" tone="info">Doing</Badge>{/snippet}
      {#snippet handle()}<Icon icon={IconGripVertical} size="md" />{/snippet}
    </ListItem>
    <ListItem variant="card" title="Dragged" handleRoom dragged leading={completed} />
  </List>
</Specimen>

<Specimen title="Details on the same line" stacked>
  <List label="Links" framed divided>
    <ListItem
      inline
      title="Lamp #12"
      detail="Pull request · harbor/lighthouse"
      leading={link}
      href="https://example.com"
      external
      showActions
    >
      {#snippet actions()}
        <IconButton size="xs" icon={IconXMark} label="Remove" />
      {/snippet}
    </ListItem>
    <ListItem
      inline
      title={LONG}
      tooltip="https://example.com/a-page"
      detail="https://example.com/a-page"
      leading={link}
      trailing="From Notion"
    />
  </List>
</Specimen>
