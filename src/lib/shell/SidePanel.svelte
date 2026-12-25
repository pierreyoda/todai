<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { PROVIDERS } from "#core/integrations";
import { dateToTodaiDate, formatDay } from "#core/time";
import { noteDrafts, noteQueryOptions } from "#domains/notes";
import {
  sprintOffers,
  sprintsDailyRefreshQueryOptions,
  sprintsQueryOptions,
  unfinishedSprint,
} from "#domains/planning";
import { SidePanelTag, TagsEmptyState, TagUpsertModal } from "#domains/tags";
import {
  accountChange,
  needsAttention,
  syncStatusQueryOptions,
  teamQueryOptions,
} from "#domains/team";
import {
  activeWorkspaceQueryOptions,
  attentionOf,
  SidePanelWorkspace,
} from "#domains/workspaces";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import IconArchiveBox from "#shared/ui/icons/IconArchiveBox.svelte";
import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
import IconClipboardDocumentCheck from "#shared/ui/icons/IconClipboardDocumentCheck.svelte";
import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import IconFolderOpen from "#shared/ui/icons/IconFolderOpen.svelte";
import IconInbox from "#shared/ui/icons/IconInbox.svelte";
import IconLink from "#shared/ui/icons/IconLink.svelte";
import IconMagnifyingGlass from "#shared/ui/icons/IconMagnifyingGlass.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import IconRectangleStack from "#shared/ui/icons/IconRectangleStack.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import IconSwatch from "#shared/ui/icons/IconSwatch.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import IconViewColumns from "#shared/ui/icons/IconViewColumns.svelte";
import NavItem from "#shared/ui/molecules/NavItem.svelte";
import Sidebar from "#shared/ui/organisms/Sidebar.svelte";
import SidebarSection from "#shared/ui/organisms/SidebarSection.svelte";
import SidebarToggle from "#shared/ui/organisms/SidebarToggle.svelte";
import { afterNavigate } from "$app/navigation";
import { PALETTE_KEYS, palette } from "./palette/paletteState.svelte";
import SidePanelLink from "./SidePanelLink.svelte";
import SidePanelSync from "./SidePanelSync.svelte";
import {
  isToggleShortcut,
  sidePanel,
  TOGGLE_SHORTCUT,
} from "./sidePanelState.svelte";
import { sidePanelTags } from "./sidePanelTags.svelte";

const tags = $derived(sidePanelTags.current);
let showTagCreationModal = $state(false);
// The header's "+" button then gives way to a more inviting one, in the section's body
const hasNoTags = $derived(tags?.list.length === 0);

let day = $state(dateToTodaiDate(new Date()));
// It stays from a page to the next, also past midnight
afterNavigate(() => {
  day = dateToTodaiDate(new Date());
});

// Only from a usable workspace's database
const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const integrationsAttention = $derived(
  PROVIDERS.some((provider) => attentionOf(activeWorkspace.data, provider)),
);
const team = createQuery(() => teamQueryOptions);
const isAccountOther = $derived(
  accountChange(team.data, activeWorkspace.data) !== undefined,
);
// Nothing can be synchronized while the workspace is connected to another account
const isSynchronized = $derived(
  !!team.data && !isAccountOther && activeWorkspace.data?.available === true,
);
const syncStatus = createQuery(() => ({
  ...syncStatusQueryOptions,
  enabled: isSynchronized,
}));
const teamAttention = $derived(
  isAccountOther || (isSynchronized && needsAttention(syncStatus.data)),
);
const note = createQuery(() => ({
  ...noteQueryOptions(day),
  enabled: activeWorkspace.data?.available === true,
}));
const sprints = createQuery(() => ({
  ...sprintsQueryOptions,
  enabled: activeWorkspace.data?.available === true,
}));
// From any page: the next sprints arrive on their own
createQuery(() => ({
  ...sprintsDailyRefreshQueryOptions,
  enabled: activeWorkspace.data?.available === true,
}));
/** The last sprint to end, if it's still to choose what to do with its incomplete tickets. */
const sprintToEnd = $derived.by(() => {
  const sprint = unfinishedSprint(sprints.data ?? [], day);
  return sprint && !sprintOffers.isDeclined(sprint.id) ? sprint : undefined;
});
// As written while it's open, rather than once saved
const todayHasNote = $derived(noteDrafts.hasNote(day, !!note.data));

// To a rail of icons, still leading to every page
const collapsed = $derived(sidePanel.collapsed);
const onkeydown = (event: KeyboardEvent) => {
  if (event.repeat || event.defaultPrevented || !isToggleShortcut(event))
    return;
  event.preventDefault();
  sidePanel.toggle();
};
</script>

<svelte:window {onkeydown} />

{#snippet createTag()}
  <IconButton
    icon={IconPlus}
    label="Create a tag"
    size="xs"
    onclick={() => (showTagCreationModal = true)}
  />
{/snippet}
{#snippet noTags()}
  <TagsEmptyState onCreate={() => (showTagCreationModal = true)} />
{/snippet}

<Sidebar {collapsed}>
  {#snippet header()}
    <SidePanelWorkspace />
  {/snippet}
  <SidebarSection as="nav" label="Pages">
    <NavItem
      label="Search"
      icon={IconMagnifyingGlass}
      hint={PALETTE_KEYS}
      aria-haspopup="dialog"
      onclick={() => palette.open()}
    />
    <SidePanelLink
      label="Today"
      icon={IconSun}
      routeId="/(workspace)"
      hint={formatDay(day)}
    >
      {#snippet items()}
        <SidePanelLink
          label="Notes"
          icon={IconDocumentText}
          routeId="/(workspace)/today/notes"
          nested
          indicator={todayHasNote ? "Today has a note" : undefined}
        />
        <SidePanelLink
          label="Kanban"
          icon={IconClipboardDocumentCheck}
          routeId="/(workspace)/today/kanban"
          nested
        />
      {/snippet}
    </SidePanelLink>
    <SidePanelLink
      label="Backlog"
      icon={IconInbox}
      routeId="/(workspace)/backlog"
    />
    <SidePanelLink
      label="Sprints"
      icon={IconFlag}
      routeId="/(workspace)/sprints"
      currentOnSubPages
      indicator={sprintToEnd
        ? `${sprintToEnd.name} ended with incomplete tickets`
        : undefined}
    />
    <SidePanelLink
      label="Chantiers"
      icon={IconRectangleStack}
      routeId="/(workspace)/chantiers"
      currentOnSubPages
    />
    <SidePanelLink
      label="Team View"
      icon={IconViewColumns}
      routeId="/(workspace)/recap"
    />
    <SidePanelLink
      label="Calendar"
      icon={IconCalendar}
      routeId="/calendar"
      currentOnSubPages
    />
  </SidebarSection>
  {#if isSynchronized}
    <SidePanelSync />
  {/if}
  {#snippet scrollable()}
    {#if tags}
      {@const { list, selectedId, onSelect } = tags}
      <SidebarSection
        title="Tags"
        collapsible
        loading={list === "loading" ? "Loading the tags…" : undefined}
        action={hasNoTags ? undefined : createTag}
        expandedOnly={hasNoTags ? noTags : undefined}
      >
        {#if list === "error"}
          <NavItem
            role="alert"
            label="Could not load the tags."
            icon={IconExclamationTriangle}
            tone="danger"
          />
        {:else if list !== "loading"}
          {#each list as tag (tag.id)}
            <SidePanelTag
              {tag}
              {collapsed}
              selected={tag.id === selectedId}
              onSelectedChanged={(selected) =>
                onSelect(selected ? tag.id : null)}
            />
          {/each}
        {/if}
      </SidebarSection>
    {/if}
  {/snippet}
  {#snippet footer()}
    <SidebarSection as="footer" title="Settings" divided>
      <SidePanelLink
        label="Workspaces"
        icon={IconFolderOpen}
        routeId="/settings/workspace"
      />
      <SidePanelLink
        label="Backups"
        icon={IconArchiveBox}
        routeId="/settings/backups"
      />
      <SidePanelLink
        label="Integrations"
        icon={IconLink}
        routeId="/settings/integrations"
        indicator={integrationsAttention
          ? "An integration needs your attention"
          : undefined}
        indicatorTone="warning"
      />
      <SidePanelLink
        label="Team"
        icon={IconUsers}
        routeId="/settings/team"
        indicator={teamAttention ? "Your team needs your attention" : undefined}
        indicatorTone="warning"
      />
      <SidePanelLink
        label="Appearance"
        icon={IconSwatch}
        routeId="/settings/appearance"
      />
    </SidebarSection>
    <SidebarToggle
      shortcut={TOGGLE_SHORTCUT}
      onToggle={() => sidePanel.toggle()}
    />
  {/snippet}
</Sidebar>
<TagUpsertModal bind:show={showTagCreationModal} />
