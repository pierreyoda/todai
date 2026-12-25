<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter", action: "Opens the page" },
  { keys: "Enter, Space", action: "Does what an item without a page does" },
];
</script>

<script lang="ts">
  import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
  import Avatar from "#shared/ui/atoms/Avatar.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconArrowDownTray from "#shared/ui/icons/IconArrowDownTray.svelte";
  import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
  import IconEllipsisVertical from "#shared/ui/icons/IconEllipsisVertical.svelte";
  import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
  import IconFlag from "#shared/ui/icons/IconFlag.svelte";
  import IconInbox from "#shared/ui/icons/IconInbox.svelte";
  import IconSun from "#shared/ui/icons/IconSun.svelte";
  import EditableText from "#shared/ui/molecules/EditableText.svelte";
  import NavItem from "#shared/ui/molecules/NavItem.svelte";
  import Specimen from "../../Specimen.svelte";

  const TAGS = [
    { name: "Harbor", color: RGB_COLOR_PRESETS[8].color, count: 12 },
    { name: "Lighthouse and everything around it", color: RGB_COLOR_PRESETS[13].color, count: 3 },
    { name: "Night", color: RGB_COLOR_PRESETS[19].color, count: 0 },
  ];
  let selected = $state<string | null>("Harbor");
  let pulled = $state(0);
  let name = $state("Beacon");
</script>

<Specimen title="Pages">
  <ul class="w-58">
    <NavItem label="Today" icon={IconSun} href="#today" current hint="Jun 2">
      {#snippet items()}
        <NavItem
          nested
          label="Notes"
          icon={IconCalendar}
          href="#notes"
          indicator="Today has a note"
        />
      {/snippet}
    </NavItem>
    <NavItem label="Backlog" icon={IconInbox} href="#backlog" count={4} />
    <NavItem
      label="Sprints"
      icon={IconFlag}
      href="#sprints"
      indicator="The sprint ended"
      indicatorTone="warning"
    />
    <NavItem label="Disabled" icon={IconFlag} disabled onclick={() => {}} />
    <NavItem label="Lighthouse" href="#lighthouse" hint="Closed">
      {#snippet leading()}
        <Avatar name="Lighthouse" shape="square" size="xs" />
      {/snippet}
    </NavItem>
  </ul>
  <ul class="w-9">
    <NavItem
      collapsed
      label="Today"
      icon={IconSun}
      href="#today"
      current
      hint="Jun 2"
    />
    <NavItem
      collapsed
      label="Sprints"
      icon={IconFlag}
      href="#sprints"
      indicator="The sprint ended"
      indicatorTone="warning"
    />
    <NavItem collapsed label="Harbor" color={RGB_COLOR_PRESETS[8].color} onclick={() => {}} />
  </ul>
</Specimen>

<Specimen title="Without a page">
  <ul class="w-58">
    <NavItem
      label="Pull"
      icon={IconArrowDownTray}
      hint="9:41"
      onclick={() => pulled++}
    />
    <NavItem
      label="Could not load the tags."
      icon={IconExclamationTriangle}
      tone="danger"
    />
  </ul>
  <Text role="status">Pulled {pulled} times</Text>
</Specimen>

<Specimen title="Tags">
  <ul class="w-58">
    {#each TAGS as { name: label, color, count } (label)}
      <NavItem
        {label}
        {color}
        {count}
        countLabel="{count} tickets"
        selected={selected === label}
        onclick={() => (selected = selected === label ? null : label)}
      >
        {#snippet action()}
          <IconButton
            icon={IconEllipsisVertical}
            label="Options for {label}"
            size="xs"
          />
        {/snippet}
      </NavItem>
    {/each}
    <NavItem label={name} color={RGB_COLOR_PRESETS[5].color}>
      {#snippet field()}
        <EditableText bind:value={name} editing label="Name of the tag" />
      {/snippet}
    </NavItem>
  </ul>
</Specimen>
