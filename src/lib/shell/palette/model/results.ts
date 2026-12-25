import {
  type Day,
  formatFullDay,
  formatRelativeDay,
  formatWeek,
} from "#core/time";
import type { WorkspaceMatches } from "#domains/agenda";
import { createFindHolders, type TeamPerson } from "#domains/people";
import {
  type Chantier,
  completedPercent,
  isUnused,
  type Sprint,
  sprintState,
  sprintsByState,
} from "#domains/planning";
import {
  heldOf,
  notionIdOf,
  type Ticket,
  type TicketPlace,
} from "#domains/tickets";
import IconCheckCircle from "#shared/ui/icons/IconCheckCircle.svelte";
import IconDocumentText from "#shared/ui/icons/IconDocumentText.svelte";
import IconFlag from "#shared/ui/icons/IconFlag.svelte";
import IconIssueNotPlanned from "#shared/ui/icons/IconIssueNotPlanned.svelte";
import IconRectangleStack from "#shared/ui/icons/IconRectangleStack.svelte";
import IconRing from "#shared/ui/icons/IconRing.svelte";
import IconUsers from "#shared/ui/icons/IconUsers.svelte";
import type {
  PaletteGroup,
  PaletteItem,
} from "#shared/ui/organisms/CommandPalette.svelte";
import { comparable } from "#shared/utils/text.ts";
import { hasWords, markWords, type TextPart } from "#shared/utils/textParts.ts";
import type { PalettePage } from "./pages";
import { placeOf } from "./places";

/** What a result leads to. */
export type Target =
  | {
      kind: "ticket";
      ticket: Ticket;
      /** The page that shows it among others, if there's one. */
      place: TicketPlace | undefined;
    }
  | { kind: "sprint" | "chantier"; id: string }
  | { kind: "note"; day: Day }
  | { kind: "person"; id: string }
  | { kind: "page"; path: string };

export type Result = PaletteItem & { target: Target };
export type ResultGroup = PaletteGroup<Result>;

/** What's searched in the page, rather than by the backend. */
export type PaletteSource = {
  today: Day;
  pages: readonly PalettePage[];
  /** The soonest first. */
  sprints: readonly Sprint[];
  chantiers: readonly Chantier[];
  people: readonly TeamPerson[];
};

/** How many of each are shown at most, while searching. */
const MAX_SHOWN = 4;
const MAX_RECENT = 5;

/** A result, before the search that it matches is known. */
type Named = {
  name: string;
  /** Nothing is left to do about it: after the others. */
  isPast?: boolean;
  item: Omit<Result, "label">;
};

const capitalized = (text: string) =>
  text.charAt(0).toUpperCase() + text.slice(1);

const plain = (text: string): TextPart[] => [{ text, match: false }];

const ticketResult = (
  source: PaletteSource,
  ticket: Ticket,
  isCancelled: boolean,
  label: readonly TextPart[],
  excerpt?: readonly TextPart[],
): Result => {
  const { sprints, people } = source;
  const place = placeOf(ticket, source);
  // Only those told by the ticket: not the user for all that they have on their own
  const holders = createFindHolders(people, true)(heldOf(ticket));
  const [holder, ...others] = Array.isArray(holders) ? holders : [];
  const who =
    holder &&
    (others.length ? `${holder.name} +${others.length}` : holder.name);
  const sprint = sprints.find(({ id }) => id === ticket.sprintId)?.name;
  const state = isCancelled
    ? { icon: IconIssueNotPlanned, iconLabel: "Cancelled", muted: true }
    : ticket.completed
      ? { icon: IconCheckCircle, iconLabel: "Completed", muted: true }
      : { icon: IconRing };
  return {
    id: `ticket:${ticket.id}`,
    label,
    excerpt,
    ...state,
    detail:
      [notionIdOf(ticket), who ?? sprint].filter(Boolean).join(" · ") ||
      undefined,
    hasAlternate: !!place,
    target: { kind: "ticket", ticket, place },
  };
};

const noteResult = (
  day: Day,
  label: readonly TextPart[],
  detail: string,
): Result => ({
  id: `note:${day}`,
  label,
  icon: IconDocumentText,
  detail,
  target: { kind: "note", day },
});

const chantierNamed = (chantier: Chantier): Named => {
  const { id, name, completedAt, count } = chantier;
  return {
    name,
    isPast: !!completedAt,
    item: {
      id: `chantier:${id}`,
      icon: completedAt ? IconCheckCircle : IconRectangleStack,
      iconLabel: completedAt ? "Completed" : undefined,
      muted: !!completedAt,
      detail: count > 0 ? `${completedPercent(chantier)}%` : undefined,
      target: { kind: "chantier", id },
    },
  };
};

const sprintNamed = (sprint: Sprint, today: Day): Named => {
  const state = sprintState(sprint, today);
  return {
    name: sprint.name,
    isPast: state === "ended",
    item: {
      id: `sprint:${sprint.id}`,
      icon: IconFlag,
      muted: state === "ended",
      detail:
        state === "current"
          ? "Current sprint"
          : formatWeek({ start: sprint.startDay, end: sprint.endDay }),
      target: { kind: "sprint", id: sprint.id },
    },
  };
};

const personNamed = ({ id, name }: TeamPerson): Named => ({
  name,
  item: {
    id: `person:${id}`,
    icon: IconUsers,
    target: { kind: "person", id },
  },
});

const pageNamed = ({ name, icon, path, isSetting }: PalettePage): Named => ({
  name,
  item: {
    id: `page:${path}`,
    icon,
    detail: isSetting ? "Settings" : undefined,
    target: { kind: "page", path },
  },
});

/** The current sprints first, then the closest to them. */
const inOrder = ({ sprints, today }: PaletteSource): Sprint[] => {
  const { current, upcoming, ended } = sprintsByState(sprints, today);
  return [...current, ...upcoming, ...ended.filter((it) => !isUnused(it))];
};

const isStart = (name: string, query: string) =>
  comparable(name).startsWith(comparable(query));

/** Those of `items` that match `query`, the best ones first, and whether the name of one starts with it. */
const matching = (title: string, items: readonly Named[], query: string) => {
  const rankOf = ({ name, isPast }: Named) =>
    (isPast ? 2 : 0) + (isStart(name, query) ? 0 : 1);
  const found = items
    .filter(({ name }) => hasWords(name, query))
    .sort((a, b) => rankOf(a) - rankOf(b))
    .slice(0, MAX_SHOWN);
  return {
    group: {
      title,
      items: found.map(({ name, item }) => ({
        ...item,
        label: markWords(name, query),
      })),
    } satisfies ResultGroup,
    isNamed: found.some(({ name }) => isStart(name, query)),
  };
};

const withItems = (groups: readonly ResultGroup[]): ResultGroup[] =>
  groups.filter(({ items }) => items.length > 0);

/** What `query` finds, in the order to show it: `matches` are those of the backend, if it could tell. */
export const searchGroups = (
  source: PaletteSource,
  query: string,
  matches: WorkspaceMatches | undefined,
): ResultGroup[] => {
  const { today, chantiers, people, pages } = source;
  const tickets: ResultGroup = {
    title: "Tickets",
    items: (matches?.tickets ?? []).map(
      ({ ticket, title, excerpt, isCancelled }) =>
        ticketResult(source, ticket, isCancelled, title, excerpt),
    ),
    note: matches?.hasMoreTickets
      ? "More tickets agree. Type more words."
      : undefined,
  };
  const notes: ResultGroup = {
    title: "Notes",
    items: (matches?.notes ?? []).map(({ day, excerpt }) =>
      noteResult(day, excerpt, capitalized(formatRelativeDay(day, today))),
    ),
  };
  const kept = chantiers.filter(({ isDismissed }) => !isDismissed);
  const named = {
    chantiers: matching("Chantiers", kept.map(chantierNamed), query),
    sprints: matching(
      "Sprints",
      inOrder(source).map((sprint) => sprintNamed(sprint, today)),
      query,
    ),
    people: matching("People", people.map(personNamed), query),
    pages: matching("Pages", pages.map(pageNamed), query),
  };

  // What's typed is then the name of one of them, more than a word of a ticket
  const isTicketId = matches?.tickets[0]?.isByNotionId ?? false;
  const isFirst = (group: ResultGroup) =>
    !isTicketId &&
    Object.values(named).some((it) => it.group === group && it.isNamed);
  const groups = [
    tickets,
    named.chantiers.group,
    named.sprints.group,
    notes,
    named.people.group,
    named.pages.group,
  ];
  return withItems([
    ...groups.filter(isFirst),
    ...groups.filter((group) => !isFirst(group)),
  ]);
};

/** What was opened last, that still exists: `undefined` for what doesn't. */
export type RecentTarget =
  | { kind: "ticket"; ticket: Ticket; isCancelled: boolean }
  | { kind: "sprint"; sprint: Sprint }
  | { kind: "chantier"; chantier: Chantier }
  | { kind: "note"; day: Day };

/** What's shown before anything is typed: `recents` are the last ones first. */
export const startGroups = (
  source: PaletteSource,
  recents: readonly (RecentTarget | undefined)[],
): ResultGroup[] => {
  const unmarked = ({ name, item }: Named): Result => ({
    ...item,
    label: plain(name),
  });
  const resultOf = (recent: RecentTarget): Result => {
    switch (recent.kind) {
      case "ticket":
        return ticketResult(
          source,
          recent.ticket,
          recent.isCancelled,
          plain(recent.ticket.title),
        );
      case "sprint":
        return unmarked(sprintNamed(recent.sprint, source.today));
      case "chantier":
        return unmarked(chantierNamed(recent.chantier));
      case "note":
        return noteResult(recent.day, plain(formatFullDay(recent.day)), "Note");
    }
  };
  return withItems([
    {
      title: "Recent",
      items: recents
        .filter((it) => it !== undefined)
        .slice(0, MAX_RECENT)
        .map(resultOf),
    },
    { title: "Pages", items: source.pages.map(pageNamed).map(unmarked) },
  ]);
};
