<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  {
    keys: "Enter, Space",
    action: "Collapses or expands the side panel, opens or closes a section",
  },
  { keys: "Enter", action: "Opens a page" },
];
</script>

<script lang="ts">
  import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
  import Avatar from "#shared/ui/atoms/Avatar.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import Surface from "#shared/ui/atoms/Surface.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconArchiveBox from "#shared/ui/icons/IconArchiveBox.svelte";
  import IconArrowDownTray from "#shared/ui/icons/IconArrowDownTray.svelte";
  import IconArrowUpTray from "#shared/ui/icons/IconArrowUpTray.svelte";
  import IconClipboardDocumentCheck from "#shared/ui/icons/IconClipboardDocumentCheck.svelte";
  import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
  import IconEllipsisVertical from "#shared/ui/icons/IconEllipsisVertical.svelte";
  import IconFlag from "#shared/ui/icons/IconFlag.svelte";
  import IconInbox from "#shared/ui/icons/IconInbox.svelte";
  import IconLink from "#shared/ui/icons/IconLink.svelte";
  import IconPlus from "#shared/ui/icons/IconPlus.svelte";
  import IconSun from "#shared/ui/icons/IconSun.svelte";
  import NavItem from "#shared/ui/molecules/NavItem.svelte";
  import Sidebar from "#shared/ui/organisms/Sidebar.svelte";
  import SidebarSection from "#shared/ui/organisms/SidebarSection.svelte";
  import SidebarToggle from "#shared/ui/organisms/SidebarToggle.svelte";
  import Specimen from "../../Specimen.svelte";

  const TAGS = [
    { name: "Harbor", color: RGB_COLOR_PRESETS[8].color, count: 12 },
    { name: "Lighthouse", color: RGB_COLOR_PRESETS[13].color, count: 3 },
    { name: "Beacon", color: RGB_COLOR_PRESETS[5].color, count: 0 },
  ];
  let isFirstCollapsed = $state(false);
  let isSecondCollapsed = $state(true);
  let selected = $state<string | null>("Lighthouse");
</script>

{#snippet panel(collapsed: boolean, onToggle: () => void, content: "tags" | "empty")}
  <Surface radius="none" class="h-200">
    <Sidebar {collapsed}>
      {#snippet header()}
        <Avatar name="Harbor" />
      {/snippet}
      <SidebarSection as="nav" label="Pages">
        <NavItem label="Today" icon={IconSun} href="#today" current hint="Jun 2">
          {#snippet items()}
            <NavItem
              nested
              label="Notes"
              icon={IconDocumentText}
              href="#notes"
              indicator="Today has a note"
            />
            <NavItem
              nested
              label="Kanban"
              icon={IconClipboardDocumentCheck}
              href="#kanban"
            />
          {/snippet}
        </NavItem>
        <NavItem label="Backlog" icon={IconInbox} href="#backlog" />
        <NavItem label="Sprints" icon={IconFlag} href="#sprints" />
      </SidebarSection>
      <SidebarSection label="Team synchronization" divided>
        <NavItem
          label="Pull"
          icon={IconArrowDownTray}
          hint="9:41"
          onclick={() => {}}
        />
        <NavItem label="Push" icon={IconArrowUpTray} count={3} onclick={() => {}} />
      </SidebarSection>
      {#snippet scrollable()}
        <SidebarSection title="Tags" collapsible>
          {#snippet action()}
            <IconButton icon={IconPlus} label="Create a tag" size="xs" />
          {/snippet}
          {#if content === "tags"}
            {#each TAGS as { name, color, count } (name)}
              <NavItem
                label={name}
                {color}
                {count}
                countLabel="{count} tickets"
                selected={selected === name}
                onclick={() => (selected = selected === name ? null : name)}
              >
                {#snippet action()}
                  <IconButton
                    icon={IconEllipsisVertical}
                    label="Options for {name}"
                    size="xs"
                  />
                {/snippet}
              </NavItem>
            {/each}
          {/if}
          {#snippet expandedOnly()}
            {#if content === "empty"}
              <Text level="muted" class="mx-2.5">
                Tags group the tickets: create a first one.
              </Text>
            {/if}
          {/snippet}
        </SidebarSection>
        {#if content === "empty"}
          <SidebarSection title="Loading" collapsible loading="Loading…" />
        {/if}
      {/snippet}
      {#snippet footer()}
        <SidebarSection as="footer" title="Settings" divided>
          <NavItem label="Backups" icon={IconArchiveBox} href="#backups" />
          <NavItem
            label="Integrations"
            icon={IconLink}
            href="#integrations"
            indicator="An integration needs your attention"
            indicatorTone="warning"
          />
        </SidebarSection>
        <SidebarToggle
          {onToggle}
          shortcut={{ label: "⌃⌘S", ariaKeyShortcuts: "Control+Meta+S" }}
        />
      {/snippet}
    </Sidebar>
  </Surface>
{/snippet}

<Specimen title="Expanded and collapsed">
  {@render panel(isFirstCollapsed, () => (isFirstCollapsed = !isFirstCollapsed), "tags")}
  {@render panel(isSecondCollapsed, () => (isSecondCollapsed = !isSecondCollapsed), "tags")}
  {@render panel(isFirstCollapsed, () => (isFirstCollapsed = !isFirstCollapsed), "empty")}
</Specimen>
