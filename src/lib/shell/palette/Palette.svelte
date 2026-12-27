<script lang="ts">
import type { UUID } from "node:crypto";
import { createQuery } from "@tanstack/svelte-query";
import { onMount, untrack } from "svelte";
import { dateToTodaiDate } from "#core/time";
import { hasSearchWords, workspaceSearchQueryOptions } from "#domains/agenda";
import {
  existingNotesQueryOptions,
  noteDrafts,
  notePath,
} from "#domains/notes";
import { teamPeopleQueryOptions } from "#domains/people";
import { chantiersQueryOptions, sprintsQueryOptions } from "#domains/planning";
import { recapView } from "#domains/recap";
import { teamQueryOptions } from "#domains/team";
import {
  createAddTicketMutation,
  createWeighing,
  onTicketOpened,
  type Ticket,
  TicketWindow,
  ticketStatusesQueryOptions,
  ticketsByIdsQueryOptions,
  ticketToShow,
} from "#domains/tickets";
import {
  activeWorkspaceQueryOptions,
  createWorkspaceSwitch,
  workspacesQueryOptions,
} from "#domains/workspaces";
import { isShortcut } from "#shared/ui/behaviors/shortcut.ts";
import CommandPalette from "#shared/ui/organisms/CommandPalette.svelte";
import { toasts } from "#shared/utils/toasts.svelte.ts";
import { afterNavigate, goto } from "$app/navigation";
import { page } from "$app/state";
import { THEME_CHOICES, theme } from "../themeState.svelte";
import { PAGES } from "./model/pages";
import { pathOf } from "./model/places";
import {
  type PaletteSource,
  type RecentTarget,
  type Result,
  type ResultGroup,
  searchGroups,
  startGroups,
} from "./model/results";
import { createNotionRefresh } from "./notionRefresh.svelte";
import { PALETTE_SHORTCUT, palette } from "./paletteState.svelte";
import { isSameItem, type RecentItem, recentItems } from "./recentItems.svelte";

/** The command palette of the application, above any page, and what it opens there. */
type PaletteProps = {
  /** Nothing to find yet. */
  disabled?: boolean;
};
const { disabled = false }: PaletteProps = $props();

let query = $state("");
const typed = $derived(query.trim());

const activeWorkspace = createQuery(() => activeWorkspaceQueryOptions);
const workspaceId = $derived(activeWorkspace.data?.id);
const enabled = $derived(
  palette.isOpen && activeWorkspace.data?.available === true,
);

const today = $derived.by(() => {
  // Again each time that it opens
  void palette.isOpen;
  return dateToTodaiDate(new Date());
});
const workspaces = createQuery(() => workspacesQueryOptions);
const sprints = createQuery(() => ({ ...sprintsQueryOptions, enabled }));
const chantiers = createQuery(() => ({ ...chantiersQueryOptions, enabled }));
const team = createQuery(() => ({ ...teamQueryOptions, enabled }));
const people = createQuery(() => ({
  ...teamPeopleQueryOptions(team.data?.login ?? null),
  enabled: enabled && !team.isPending,
}));

// What was opened last, from the palette or not

/** What the page shows, if it's one of them. */
const current = $derived.by((): RecentItem | undefined => {
  const { id, day } = page.params;
  switch (page.route.id) {
    case "/(workspace)/sprints/[id]":
      return id ? { kind: "sprint", id } : undefined;
    case "/(workspace)/chantiers/[id]":
      return id ? { kind: "chantier", id } : undefined;
    case "/(workspace)/calendar/notes/[day]":
      return day ? { kind: "note", id: day } : undefined;
    case "/(workspace)/today/notes":
      return { kind: "note", id: dateToTodaiDate(new Date()) };
    default:
      return undefined;
  }
});
const remember = (item: RecentItem) => {
  if (workspaceId) recentItems.add(workspaceId, item);
};
$effect(() => {
  if (!current || !workspaceId) return;
  const item = current;
  untrack(() => remember(item));
});
onMount(() => onTicketOpened((id) => remember({ kind: "ticket", id })));

const recents = $derived(
  enabled && workspaceId
    ? recentItems.in(workspaceId).filter((it) => !isSameItem(it, current))
    : [],
);
const idsOf = (kind: RecentItem["kind"]) =>
  recents.filter((it) => it.kind === kind).map(({ id }) => id);
const recentTickets = createQuery(() => ({
  ...ticketsByIdsQueryOptions(idsOf("ticket")),
  enabled,
}));
const statuses = createQuery(() => ({
  ...ticketStatusesQueryOptions,
  enabled,
}));
const recentNotes = createQuery(() => ({
  ...existingNotesQueryOptions(idsOf("note")),
  enabled,
}));

const recentTargets = $derived.by(() => {
  const { stateOf } = createWeighing(statuses.data?.statuses ?? []);
  const noteDays = idsOf("note").filter((day) =>
    noteDrafts.hasNote(day, !!recentNotes.data?.includes(day)),
  );
  return recents.map(({ kind, id }): RecentTarget | undefined => {
    switch (kind) {
      case "ticket": {
        const ticket = recentTickets.data?.find((it) => it.id === id);
        return (
          ticket && {
            kind,
            ticket,
            isCancelled: stateOf(ticket) === "cancelled",
          }
        );
      }
      case "sprint": {
        const sprint = sprints.data?.find((it) => it.id === id);
        return sprint && { kind, sprint };
      }
      case "chantier": {
        const chantier = chantiers.data?.find((it) => it.id === id);
        return chantier && { kind, chantier };
      }
      case "note":
        return noteDays.includes(id) ? { kind, day: id } : undefined;
      default:
        return undefined;
    }
  });
});

const notionRefresh = createNotionRefresh(() => ({
  enabled,
  chantierId: current?.kind === "chantier" ? (current.id as UUID) : undefined,
}));

// The results

const source = $derived<PaletteSource>({
  today,
  isUsable: activeWorkspace.data?.available === true,
  pages: PAGES,
  sprints: sprints.data ?? [],
  chantiers: chantiers.data ?? [],
  people: people.data?.people ?? [],
  canRefresh: notionRefresh.isAvailable,
  workspaces: (workspaces.data ?? []).filter(({ isActive }) => !isActive),
  themes: THEME_CHOICES.filter((choice) => choice !== theme.choice),
});
const isReady = $derived(
  !activeWorkspace.isPending &&
    !notionRefresh.isLoading &&
    ![sprints, chantiers, team, people, recentTickets, statuses, recentNotes]
      // Not those that aren't asked
      .some(({ isLoading }) => isLoading),
);
const isSearched = $derived(enabled && hasSearchWords(typed));
/** What the backend is asked for: what's typed, once it answered about what was typed before. */
let asked = $state("");
const search = createQuery(() => ({
  ...workspaceSearchQueryOptions(asked),
  enabled: isSearched && hasSearchWords(asked),
}));
// One search at a time: the backend would do them all, one after the other, before the last one
$effect.pre(() => {
  if (!search.isFetching) asked = typed;
});
const isSearching = $derived(
  isSearched && (asked !== typed || search.isPending),
);
/** Those of what's typed: `undefined` until they're known. */
const found = $derived.by((): ResultGroup[] | undefined => {
  if (!palette.isOpen || !isReady) return undefined;
  if (typed === "") return startGroups(source, recentTargets);
  if (isSearching) return undefined;
  return searchGroups(source, typed, search.data);
});
/** The last ones known, shown meanwhile. */
let last = $state.raw<ResultGroup[]>([]);
$effect.pre(() => {
  if (found) last = found;
  else if (!palette.isOpen) last = [];
});

// What it does

let openedTicketId = $state<Ticket["id"]>();

const switchWorkspace = createWorkspaceSwitch();

/** What's typed, while it becomes a ticket, or since it couldn't. */
let creating = $state<string>();
let creationError = $state<{ title: string; text: string }>();
const addTicket = createAddTicketMutation({
  onSuccess: ({ id, title }) => {
    // Unless the user closed it and searches something else meanwhile
    if (creating === typed) palette.isOpen = false;
    creating = undefined;
    toasts.show(`Created “${title}”`, {
      action: { label: "Open", onClick: () => (openedTicketId = id) },
    });
  },
  onError: (error, { title }) => {
    creating = undefined;
    const text = `Could not create the ticket: ${error}`;
    if (palette.isOpen && title === typed) creationError = { title, text };
    else toasts.show(text, { tone: "error" });
  },
});
const create = (title: string) => {
  creating = title;
  creationError = undefined;
  addTicket.mutate({
    planning: { day: dateToTodaiDate(new Date()) },
    title,
  });
};
const error = $derived.by(() => {
  if (creationError?.title === typed) return creationError.text;
  return isSearched && !isSearching && search.isError
    ? "Could not search the tickets and the notes"
    : undefined;
});

/** What to show on the page that's about to open. A note not saved yet can delay it, or keep the user from leaving. */
let next: { path: string; show: () => void } | undefined;
const goToShow = (path: string, show: () => void) => {
  if (page.url.pathname === path) return show();
  next = { path, show };
  return goto(path);
};
afterNavigate(({ to }) => {
  // The last page couldn't show it
  ticketToShow.clear();
  recapView.personToShow = undefined;
  if (next && to?.url.pathname === next.path) next.show();
  next = undefined;
});

const open = ({ target }: Result, { alternate }: { alternate: boolean }) => {
  switch (target.kind) {
    case "ticket": {
      const { ticket, place } = target;
      if (alternate && place)
        return goToShow(pathOf(place), () => ticketToShow.show(ticket, place));
      openedTicketId = ticket.id;
      return;
    }
    case "sprint":
      return goto(`/sprints/${target.id}`);
    case "chantier":
      return goto(`/chantiers/${target.id}`);
    case "note":
      return goto(notePath(target.day, today));
    case "person":
      return goToShow("/recap", () => (recapView.personToShow = target.id));
    case "page":
      return goto(target.path);
    case "create":
      return create(target.title);
    case "refresh":
      return notionRefresh.run();
    case "workspace":
      return switchWorkspace(target.workspace);
    case "theme":
      return theme.choose(target.choice);
  }
};

const onkeydown = (event: KeyboardEvent) => {
  if (!isShortcut(event, PALETTE_SHORTCUT)) return;
  // Else the system prints the page: even while the palette can't open
  event.preventDefault();
  if (event.repeat || event.isComposing) return;
  if (palette.isOpen) palette.isOpen = false;
  else if (!disabled && !document.querySelector("dialog:modal")) palette.open();
};
</script>

<svelte:window {onkeydown} />

<CommandPalette
  bind:show={palette.isOpen}
  bind:query
  label="Search or go to"
  placeholder="Search a ticket, a page, a person…"
  groups={found ?? last}
  searching={palette.isOpen && !found}
  pending={creating !== undefined}
  {error}
  alternateLabel="show in its list"
  onPick={open}
/>

{#if openedTicketId}
  <TicketWindow id={openedTicketId} onClose={() => (openedTicketId = undefined)} />
{/if}
