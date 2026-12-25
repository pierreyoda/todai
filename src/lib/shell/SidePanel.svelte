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
import type { Tag } from "#domains/tags";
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
import IconArchiveBox from "#shared/ui/icons/IconArchiveBox.svelte";
import IconCalendar from "#shared/ui/icons/IconCalendar.svelte";
import IconClipboardDocumentCheck from "#shared/ui/icons/IconClipboardDocumentCheck.svelte";
import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
import IconExclamationTriangle from "#shared/ui/icons/IconExclamationTriangle.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import IconFolderOpen from "#shared/ui/icons/IconFolderOpen.svelte";
import IconInbox from "#shared/ui/icons/IconInbox.svelte";
import IconLink from "#shared/ui/icons/IconLink.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import IconRectangleStack from "#shared/ui/icons/IconRectangleStack.svelte";
import IconSun from "#shared/ui/icons/IconSun.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import IconViewColumns from "#shared/ui/icons/IconViewColumns.svelte";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import SidePanelLink from "./SidePanelLink.svelte";
import SidePanelSync from "./SidePanelSync.svelte";
import SidePanelToggle from "./SidePanelToggle.svelte";
import { isToggleShortcut, sidePanel } from "./sidePanelState.svelte";

type SidePanelProps = {
  tags?: readonly Tag[] | "error" | "loading";
  selectedTagId?: Tag["id"] | null;
  onSelectedTagChanged?: (tagId: Tag["id"] | null) => void;
};

const { tags, selectedTagId, onSelectedTagChanged }: SidePanelProps = $props();

let showTagCreationModal = $state(false);
// The header's "+" button then gives way to a more inviting one, in the section's body
const hasNoTags = $derived(Array.isArray(tags) && tags.length === 0);

const day = dateToTodaiDate(new Date());
const today = formatDay(day);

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

<aside class={["side-panel", collapsed && "collapsed"]}>
  <SidePanelWorkspace {collapsed} />
  <nav aria-label="Pages">
    <ul class="links">
      <li>
        <SidePanelLink label="Today" routeId="/(workspace)" hint={today}>
          {#snippet icon()}
            <IconSun />
          {/snippet}
        </SidePanelLink>
        <ul class="sublinks" aria-label="Today">
          <li>
            <SidePanelLink
              label="Notes"
              routeId="/(workspace)/today/notes"
              nested
              indicator={todayHasNote ? "Today has a note" : undefined}
            >
              {#snippet icon()}
                <IconDocumentText />
              {/snippet}
            </SidePanelLink>
          </li>
          <li>
            <SidePanelLink
              label="Kanban"
              routeId="/(workspace)/today/kanban"
              nested
            >
              {#snippet icon()}
                <IconClipboardDocumentCheck />
              {/snippet}
            </SidePanelLink>
          </li>
        </ul>
      </li>
      <li>
        <SidePanelLink label="Backlog" routeId="/(workspace)/backlog">
          {#snippet icon()}
            <IconInbox />
          {/snippet}
        </SidePanelLink>
      </li>
      <li>
        <SidePanelLink
          label="Sprints"
          routeId="/(workspace)/sprints"
          currentOnSubPages
          indicator={sprintToEnd
            ? `${sprintToEnd.name} ended with incomplete tickets`
            : undefined}
        >
          {#snippet icon()}
            <IconFlag />
          {/snippet}
        </SidePanelLink>
      </li>
      <li>
        <SidePanelLink
          label="Chantiers"
          routeId="/(workspace)/chantiers"
          currentOnSubPages
        >
          {#snippet icon()}
            <IconRectangleStack />
          {/snippet}
        </SidePanelLink>
      </li>
      <li>
        <SidePanelLink label="Team Recap" routeId="/(workspace)/recap">
          {#snippet icon()}
            <IconViewColumns />
          {/snippet}
        </SidePanelLink>
      </li>
      <li>
        <SidePanelLink label="Calendar" routeId="/calendar" currentOnSubPages>
          {#snippet icon()}
            <IconCalendar />
          {/snippet}
        </SidePanelLink>
      </li>
    </ul>
  </nav>
  {#if isSynchronized}
    <SidePanelSync />
  {/if}
  <!-- The only part to scroll, so that the pages and settings stay in reach -->
  <div class="scrollable">
    {#if tags}
      <section class="tags-section">
        <Collapse open headingLevel={2}>
          {#snippet summary()}
            <span class="section-title">Tags</span>
          {/snippet}
          <div class="pt-1">
            {#if tags === "error"}
              <p class="status error" role="alert">
                <IconExclamationTriangle class="shrink-0" />
                Could not load the tags.
              </p>
            {:else if tags === "loading"}
              <p class="sr-only" role="status">Loading the tags…</p>
              <!-- Placeholder rows, about as wide as tags names -->
              <ul class="skeleton" aria-hidden="true">
                {#each [70, 45, 60] as width (width)}
                  <li>
                    <span class="dot"></span>
                    <span class="bar" style:width="{width}%"></span>
                  </li>
                {/each}
              </ul>
            {:else if hasNoTags}
              <div class="empty">
                <TagsEmptyState
                  onCreate={() => (showTagCreationModal = true)}
                />
              </div>
            {:else}
              <ol class="tags">
                {#each tags as tag (tag.id)}
                  <SidePanelTag
                    {tag}
                    {collapsed}
                    selected={tag.id === selectedTagId}
                    onSelectedChanged={(selected) =>
                      onSelectedTagChanged?.(selected ? tag.id : null)}
                  />
                {/each}
              </ol>
            {/if}
          </div>
        </Collapse>
        <!-- Next to the toggle rather than within it: buttons can't be nested -->
        {#if !hasNoTags}
          <button
            type="button"
            class="add-tag"
            title="Create a tag"
            aria-label="Create a tag"
            onclick={() => (showTagCreationModal = true)}
          >
            <IconPlus />
          </button>
        {/if}
        <TagUpsertModal bind:show={showTagCreationModal} />
      </section>
    {/if}
  </div>
  <footer class="settings">
    <h2 class="section-title">Settings</h2>
    <SidePanelLink label="Workspaces" routeId="/settings/workspace">
      {#snippet icon()}
        <IconFolderOpen />
      {/snippet}
    </SidePanelLink>
    <SidePanelLink label="Backups" routeId="/settings/backups">
      {#snippet icon()}
        <IconArchiveBox />
      {/snippet}
    </SidePanelLink>
    <SidePanelLink
      label="Integrations"
      routeId="/settings/integrations"
      indicator={integrationsAttention
        ? "An integration needs your attention"
        : undefined}
      indicatorTone="warning"
    >
      {#snippet icon()}
        <IconLink />
      {/snippet}
    </SidePanelLink>
    <SidePanelLink
      label="Team"
      routeId="/settings/team"
      indicator={teamAttention ? "Your team needs your attention" : undefined}
      indicatorTone="warning"
    >
      {#snippet icon()}
        <IconUsers />
      {/snippet}
    </SidePanelLink>
  </footer>
  <SidePanelToggle />
</aside>

<style lang="postcss">
  @reference "tailwindcss";

  .side-panel {
    /* Layout: never shrinks for the page's content, next to it */
    @apply flex h-full w-64 shrink-0 flex-col gap-4 p-3;
    /* Surface: a shade darker than the page, which reads as the app's frame. Exposed for the elements cut out of it. */
    @apply [--side-panel-bg:color-mix(in_oklab,var(--color-slate-900)_55%,var(--color-slate-950))];
    @apply border-r border-white/5 bg-(--side-panel-bg);

    /*
     * Collapsing, its width eases out with a long tail, which reads as it settling. What it holds clips to that width
     * without scrolling (menus and tooltips are shown on top of it), and lines up with the icons' column.
     */
    --side-panel-ease: cubic-bezier(0.32, 0.72, 0, 1);
    @apply overflow-x-clip transition-[width] duration-300 ease-(--side-panel-ease) motion-reduce:transition-none;
    /*
     * How the labels (and what goes with them) fade, exposed for the elements of the panel: out as fast as the width
     * first shrinks, back in once it has made room. With `visibility` for controls, so that hidden ones can't be
     * focused: `opacity: 0` and `visibility: hidden` while collapsed, with `--side-panel-fade-out` as the transition.
     * Collapsing, labels keep their width rather than being truncated: they slide under the panel's edge.
     */
    --side-panel-fade-out: opacity 100ms ease-out, visibility 100ms;
    --side-panel-fade-in: opacity 200ms ease-out 100ms, visibility 200ms 100ms;

    /* In a window too short for the pages and the settings, all of it scrolls rather than being squashed */
    @media (height < 45rem) {
      @apply overflow-x-hidden overflow-y-auto [scrollbar-width:none];

      > :global(*) {
        @apply shrink-0;
      }
    }

    /* A rail as wide as the icons, with the panel's padding on each side */
    &.collapsed {
      @apply w-[calc(--spacing(15)+1px)];
    }
  }

  .links {
    @apply flex flex-col gap-0.5;
  }

  /* Sub-pages, hanging from their page's icon: their icons line up with its label */
  .sublinks {
    @apply mt-0.5 ml-4.25 flex flex-col gap-0.5 border-l border-white/10 pl-2.25;
    @apply transition-[margin,padding,border-color] duration-300 ease-(--side-panel-ease) motion-reduce:transition-none;

    /* In the rail, under their page's icon: their border then makes up for the margin */
    .collapsed & {
      @apply -ml-px border-transparent pl-0;
    }
  }

  .scrollable {
    /* Bleeds into the panel's padding, so that the scrollbar sits against its edge */
    @apply -mx-3 min-h-0 flex-1 overflow-x-hidden overflow-y-auto px-3;

    /* Too narrow in the rail for a scrollbar taking room */
    .collapsed & {
      @apply [scrollbar-width:none];
    }
  }

  .tags-section {
    @apply relative;
    /* Lines up the chevron and title with the links' icons and labels */
    :global(.toggle) {
      @apply gap-3 px-2.5;
    }
    :global(.heading) {
      transition: var(--side-panel-fade-in);
    }
  }

  /* In the rail, the sections' headings give way to a short rule, centered between them and what's above */
  .tags-section,
  .settings {
    &::before {
      content: "";
      @apply pointer-events-none absolute left-2 h-px w-5 bg-white/10 opacity-0;
      transition: var(--side-panel-fade-out);
    }
    .collapsed &::before {
      @apply opacity-100;
      transition: var(--side-panel-fade-in);
    }
  }

  .tags-section::before {
    /* Centered on the toggle */
    @apply top-[calc(--spacing(9)/2)];
  }

  .collapsed .tags-section :global(.heading),
  .collapsed .add-tag,
  .collapsed .empty {
    @apply invisible opacity-0;
    transition: var(--side-panel-fade-out);
  }

  .section-title {
    @apply text-xs/6 font-semibold tracking-wider text-slate-400 uppercase;
  }

  .add-tag {
    /* Layout: centered on the section's toggle */
    @apply absolute top-1.5 right-1.5 grid size-6 cursor-pointer place-items-center rounded-md;
    /* States */
    @apply text-slate-400 hover:bg-white/10 hover:text-white;
    transition:
      color 150ms,
      background-color 150ms,
      var(--side-panel-fade-in);
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .tags {
    @apply flex flex-col gap-0.5;
  }

  /* As wide as in the expanded panel, so that collapsing it doesn't wrap its text: it's clipped and hidden instead */
  .empty {
    @apply w-58;
    transition: var(--side-panel-fade-in);
  }

  .status {
    @apply flex items-center gap-2 px-2.5 py-1.5 text-sm whitespace-nowrap text-slate-400;
    &.error {
      @apply text-red-400;
    }
  }

  .skeleton {
    @apply flex flex-col gap-0.5;
    li {
      @apply flex items-center gap-3 px-2.5 py-1.5;
    }
    .dot {
      /* Centered where the tags' dots are */
      @apply mx-0.75 size-2.5 shrink-0 rounded-full bg-white/10;
    }
    .bar {
      @apply h-2.5 rounded-full bg-white/10;
    }
    .dot,
    .bar {
      @apply my-1.75 animate-pulse motion-reduce:animate-none;
    }
  }

  .settings {
    @apply relative flex flex-col gap-1 border-t border-white/5 pt-3;
    @apply transition-[border-color] duration-300;
    .section-title {
      @apply px-2.5;
      transition: var(--side-panel-fade-in);
    }

    /* Its border gives way to the rule too, centered on the border and title */
    .collapsed & {
      @apply border-transparent;
      .section-title {
        @apply opacity-0;
        transition: var(--side-panel-fade-out);
      }
    }
    &::before {
      @apply top-[calc((--spacing(3)+--spacing(6)-1px)/2)];
    }
  }
</style>
