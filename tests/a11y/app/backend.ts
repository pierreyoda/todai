import type { UUID } from "node:crypto";
import type { PeopleTickets } from "../../../src/lib/domains/people/model/types";
import type {
  ChantierPage,
  FoundSprint,
} from "../../../src/lib/domains/planning/model/notionTypes";
import type {
  Chantier,
  Progress,
  ProgressState,
  Sprint,
  WeightCount,
} from "../../../src/lib/domains/planning/model/types";
import type { RecapStatus } from "../../../src/lib/domains/recap/model/types";
import type { Tag } from "../../../src/lib/domains/tags/model/types";
import type {
  LinkSnapshot,
  ParsedLink,
  TicketLink,
} from "../../../src/lib/domains/tickets/links/model/types";
import type {
  Planning,
  Ticket,
  TicketMonth,
  TicketScope,
} from "../../../src/lib/domains/tickets/model/types";
import type {
  SyncScope,
  SyncStop,
} from "../../../src/lib/domains/tickets/sync/model/types";
import type { Workspace } from "../../../src/lib/domains/workspaces/model/types";
import type { StoredChantier, StoredSprint, StoredTicket } from "./builders";
import type { CommandName, Handlers } from "./commands";
import type { AppData, WorkspaceContent } from "./data";

/** What a test can see, and change, of the simulated backend: `window.__backend` in the page. */
export type Backend = {
  /** Changed by the commands. */
  data: AppData;
  calls: { name: string; args: unknown }[];
  /** The commands that it doesn't know: the page needs an answer that it doesn't have. */
  unknown: string[];
  /** How many commands are to be answered, but those of `pending`. */
  inFlight: number;
  /** The commands that are never answered. */
  pending: readonly CommandName[] | "all";
  /** The commands that fail, with their error. */
  failing: Partial<Record<CommandName, string>>;
};

declare global {
  interface Window {
    __backend: Backend;
  }
}

export type BackendSetup = {
  /** An `AppData`, in JSON. */
  data: string;
} & Partial<Pick<Backend, "pending" | "failing">>;

/**
 * Simulates the Rust backend of the application, in memory: to be given to `page.addInitScript`. It runs in the page, so
 * it can't use anything from out of its body.
 */
export const installBackend = ({
  data: json,
  pending = [],
  failing = {},
}: BackendSetup) => {
  const data: AppData = JSON.parse(json, (key, value) =>
    /At$/.test(key) && typeof value === "string" ? new Date(value) : value,
  );
  const backend: Backend = {
    data,
    calls: [],
    unknown: [],
    inFlight: 0,
    pending,
    failing,
  };
  window.__backend = backend;

  const now = () => new Date();
  const today = () => now().toISOString().slice(0, 10);
  let created = 0;
  const newId = (): UUID => {
    created += 1;
    return `0194a0c0-00ff-7000-8000-${String(created).padStart(12, "0")}`;
  };
  const found = <T>(item: T | undefined, what: string): T => {
    if (item === undefined) throw `This ${what} doesn't exist anymore`;
    return item;
  };
  const named = (name: string): string => {
    if (!name.trim()) throw "A name is needed";
    return name.trim();
  };
  const byName = <T extends { name: string }>(items: readonly T[]): T[] =>
    items.toSorted((a, b) => a.name.localeCompare(b.name, "en"));

  // The workspaces

  const activeWorkspace = () =>
    data.workspaces.find(({ isActive }) => isActive);
  const workspaceOf = (id: UUID): Workspace =>
    found(
      data.workspaces.find((it) => it.id === id),
      "workspace",
    );
  const content = (): WorkspaceContent => {
    const active = activeWorkspace();
    if (!active?.available) throw "No workspace is open";
    return found(data.contents[active.id], "workspace");
  };
  const activate = (workspace: Workspace): Workspace => {
    for (const other of data.workspaces) other.isActive = false;
    workspace.isActive = true;
    workspace.lastOpenedAt = now();
    return workspace;
  };
  const newContent = (): WorkspaceContent => ({
    tags: [],
    tickets: [],
    sprints: [],
    chantiers: [],
    notes: [],
    teamNotes: [],
    team: null,
    members: [],
    sync: {
      toPush: 0,
      inReview: 0,
      conflicts: 0,
      incorrect: [],
      proposal: null,
      lastPulledAt: null,
    },
    changes: [],
    conflicts: [],
    notionDatabase: null,
    doneRules: [],
    statuses: { statuses: [], isArranged: false, dateColumns: [] },
    bulkEdit: null,
    sprintColumn: null,
    ticketSyncs: {},
    sprintOffers: {},
    matchingTickets: {},
    teamPeople: { people: [], suggestions: [], missingMembers: [] },
    ticketPeople: [],
  });
  const addWorkspace = (
    name: string,
    path: string,
    values = newContent(),
  ): Workspace => {
    if (data.workspaces.some((it) => it.path === path))
      throw `A workspace already uses ${path}`;
    const workspace: Workspace = {
      id: newId(),
      name: named(name),
      path,
      isActive: false,
      available: true,
      previousSchema: false,
      createdAt: now(),
      lastOpenedAt: null,
      lastBackupAt: null,
      githubLogin: null,
      autoBackup: true,
      autoBackupKeep: 5,
      linksAutoRefresh: true,
      linksSuggestDone: true,
      linksPasteToCreate: true,
    };
    data.workspaces.push(workspace);
    data.contents[workspace.id] = values;
    return activate(workspace);
  };

  // The tickets

  const isKept = ({ deletedAt }: { deletedAt: Date | null }) => !deletedAt;
  const tickets = () => content().tickets.filter(isKept);
  const ticketOf = (id: UUID): StoredTicket =>
    found(
      tickets().find((it) => it.id === id),
      "ticket",
    );
  const tagsAmong = (ids: readonly UUID[]): readonly UUID[] => {
    const kept = content().tags.filter(isKept);
    for (const id of ids)
      found(
        kept.find((tag) => tag.id === id),
        "tag",
      );
    return ids;
  };
  /** As the application gets it. */
  const shown = ({ people: _, dates: __, ...ticket }: StoredTicket): Ticket => {
    const kept = new Set(
      content()
        .tags.filter(isKept)
        .map(({ id }) => id),
    );
    return { ...ticket, tagIds: ticket.tagIds.filter((id) => kept.has(id)) };
  };
  const isPlanned = (scope: TicketScope) => (ticket: Ticket) => {
    switch (scope.kind) {
      case "day":
        return ticket.day === scope.day;
      case "backlog":
        return !ticket.day && !ticket.sprintId && !ticket.completed;
      case "sprint":
        return ticket.sprintId === scope.id;
      case "chantier":
        return ticket.chantierId === scope.id;
    }
  };
  const isBetween = (start: string, end: string) => (item: { day: string }) =>
    item.day >= start && item.day <= end;
  const withDay = (ticket: Ticket) =>
    ticket.day === null ? [] : [{ ...ticket, day: ticket.day }];
  const renumber = () => {
    for (const [index, ticket] of content().tickets.entries())
      ticket.position = String(index + 1).padStart(6, "0");
  };
  const complete = (ticket: StoredTicket, completed: boolean) => {
    if (ticket.completed === completed) return;
    ticket.completed = completed;
    ticket.completedAt = completed ? now() : null;
  };
  const addTicket = (
    title: string,
    { day, sprintId, chantierId }: Planning,
    values: Partial<StoredTicket> = {},
  ): StoredTicket => {
    if (!title.trim()) throw "A title is needed";
    const ticket: StoredTicket = {
      id: newId(),
      day: day ?? null,
      sprintId: sprintId ?? null,
      chantierId: chantierId ?? null,
      assignee: null,
      title: title.trim(),
      description: null,
      estimate: null,
      completedAt: null,
      deletedAt: null,
      startedAt: null,
      completed: false,
      position: "",
      createdAt: now(),
      updatedAt: now(),
      urgent: false,
      tagIds: [],
      links: [],
      people: [],
      dates: [],
      ...values,
    };
    content().tickets.push(ticket);
    renumber();
    return ticket;
  };
  /** Whether it's the user's: a regular one always is. */
  const isMine = ({ notion, people }: StoredTicket): boolean =>
    !notion || people.includes(activeWorkspace()?.notion?.userId ?? "");

  // Their links

  const parseLink = (text: string): ParsedLink => {
    const url = URL.parse(
      /^https?:\/\//i.test(text) ? text : `https://${text}`,
    );
    if (!url?.hostname.includes(".")) throw "This isn't a web address";
    const github = /^\/([^/]+)\/([^/]+)\/(pull|issues)\/(\d+)/.exec(
      url.pathname,
    );
    if (url.hostname.endsWith("github.com") && github) {
      const [, owner, repo, kind, number] = github;
      return {
        kind: kind === "pull" ? "github_pull" : "github_issue",
        url: `https://github.com/${owner}/${repo}/${kind}/${number}`,
        label: `${repo}#${number}`,
        github: { owner, repo, number: Number(number) },
      };
    }
    const page = /([0-9a-f]{32})$/.exec(url.pathname);
    if (/(^|\.)notion\.(so|site|com)$/.test(url.hostname) && page) {
      const slug = url.pathname.slice(1, -33).replaceAll("-", " ");
      return {
        kind: "notion",
        url: `https://www.notion.so${url.pathname}`,
        label: slug || "Notion page",
        notion: { id: page[1] },
      };
    }
    return { kind: "url", url: url.href, label: url.hostname };
  };
  /** What its provider tells of a link: nothing if the workspace isn't connected to it. */
  const snapshotOf = (link: ParsedLink): LinkSnapshot | undefined => {
    const workspace = activeWorkspace();
    if (link.notion ? !workspace?.notion : !workspace?.githubLogin)
      return undefined;
    const known = content()
      .tickets.flatMap(({ links }) => links)
      .find(({ url, snapshot }) => url === link.url && snapshot)?.snapshot;
    if (known) return known;
    const updatedAt = new Date(now().getTime() - 3_600_000);
    switch (link.kind) {
      case "github_pull":
        return {
          type: "pull_request",
          title: "Send the changes in smaller groups",
          state: "open",
          isDraft: false,
          reviewDecision: "review_required",
          additions: 62,
          deletions: 14,
          changedFiles: 4,
          headRef: "smaller-groups",
          baseRef: "main",
          author: "milo-arden",
          updatedAt,
          closes: [],
        };
      case "github_issue":
        return {
          type: "issue",
          title: "The calendar forgets where it was scrolled",
          state: "open",
          author: "yuki-halloran",
          updatedAt,
          assignees: [],
          labels: [{ name: "calendar", color: "#0e8a16" }],
          comments: 2,
          closedBy: [],
        };
      case "notion":
        return {
          type: "notion_page",
          title: link.label,
          status: { name: "In progress", color: "blue", group: "in_progress" },
          assignees: ["Ines Calder"],
          tags: [],
          lastEditedAt: updatedAt,
          inTrash: false,
          database: { dataSourceId: "ds-docs", title: "Documents" },
        };
      case "url":
        return undefined;
    }
  };
  const addLinks = (
    ticket: StoredTicket,
    urls: readonly string[],
  ): TicketLink[] => {
    const added = urls.map((url): TicketLink => {
      const link = parseLink(url);
      if (ticket.links.some((it) => it.url === link.url))
        throw "The ticket already has this link";
      const snapshot = snapshotOf(link);
      return {
        ...link,
        id: newId(),
        ticketId: ticket.id,
        createdAt: now(),
        ...(snapshot && { snapshot, fetchedAt: now() }),
      };
    });
    ticket.links = [...ticket.links, ...added];
    return added;
  };

  // The sprints and the chantiers

  const statusOf = ({ notion, links }: Ticket): string | undefined => {
    const page = links.find(({ notion: it }) => it?.id === notion?.pageId);
    return page?.snapshot?.type === "notion_page"
      ? page.snapshot.status?.name
      : undefined;
  };
  const stateOf = (ticket: StoredTicket): ProgressState => {
    const name = ticket.notion && statusOf(ticket);
    const { statuses } = content().statuses;
    if (statuses.some((it) => it.isCancelled && it.name === name))
      return "cancelled";
    if (ticket.completed) return "completed";
    if (statuses.some((it) => it.isAlmostDone && it.name === name))
      return "almostDone";
    return ticket.startedAt ? "started" : "left";
  };
  const weightOf = ({ estimate }: Ticket): number | null =>
    estimate?.unit === "points" ? estimate.value : null;
  const progressOf = (some: readonly StoredTicket[]): Progress => {
    const weights: WeightCount[] = [];
    for (const ticket of some) {
      const state = stateOf(ticket);
      const weight = weightOf(ticket);
      const same = weights.find(
        (it) => it.state === state && it.weight === weight,
      );
      if (same) same.count += 1;
      else weights.push({ state, weight, count: 1 });
    }
    const count = (state: ProgressState) =>
      some.filter((ticket) => stateOf(ticket) === state).length;
    return {
      count: some.length - count("cancelled"),
      completedCount: count("completed"),
      almostDoneCount: count("almostDone"),
      startedCount: count("started"),
      cancelledCount: count("cancelled"),
      weights,
    };
  };
  const leftIn = (sprint: StoredSprint): StoredTicket[] =>
    sprint.endDay < today()
      ? tickets().filter(
          (it) =>
            it.sprintId === sprint.id &&
            !it.completed &&
            stateOf(it) !== "cancelled" &&
            isMine(it),
        )
      : [];
  const sprintOf = (id: UUID): StoredSprint =>
    found(
      content().sprints.find((it) => it.id === id),
      "sprint",
    );
  const chantierOf = (id: UUID): StoredChantier =>
    found(
      content().chantiers.find((it) => it.id === id),
      "chantier",
    );
  const shownSprint = (sprint: StoredSprint): Sprint => ({
    ...sprint,
    ...progressOf(tickets().filter((it) => it.sprintId === sprint.id)),
    leftCount: leftIn(sprint).length,
  });
  const shownChantier = (chantier: StoredChantier): Chantier => ({
    ...chantier,
    ...progressOf(tickets().filter((it) => it.chantierId === chantier.id)),
  });
  const setup = () => {
    const { notionDatabase } = content();
    if (!notionDatabase) throw "This workspace has no Notion database";
    return notionDatabase;
  };
  const isFinished = ({ status }: ChantierPage): boolean =>
    setup().database.finishedOptions.some(({ id }) => id === status?.id);
  const linkPage = (chantier: StoredChantier, page: ChantierPage) => {
    chantier.name = page.title || "Untitled";
    chantier.completedAt = isFinished(page) ? now() : null;
    chantier.notion = {
      pageId: page.pageId,
      url: `https://www.notion.so/${page.pageId}`,
      page,
      isAvailable: true,
    };
  };

  // The synchronization of their tickets

  const setSynced = ({ kind, id }: SyncScope, isOn: boolean) => {
    if (kind === "sprint") sprintOf(id).syncTickets = isOn;
    const { ticketSyncs } = content();
    if (!isOn) {
      delete ticketSyncs[id];
      return;
    }
    ticketSyncs[id] = {
      isOn,
      checkedAt: now(),
      deleted: 0,
      unavailable: 0,
      continued: 0,
      isOver: false,
      teams: null,
      elsewhere: [],
    };
  };
  /** What becomes of the synced tickets of `scope` once it isn't anymore. */
  const departures = ({ kind, id }: SyncScope) => {
    const { ticketSyncs } = content();
    const synced = tickets().filter(
      (it) =>
        it.notion && (kind === "sprint" ? it.sprintId : it.chantierId) === id,
    );
    const isElsewhere = ({ sprintId, chantierId }: StoredTicket) => {
      const other = kind === "sprint" ? chantierId : sprintId;
      return !!other && !!ticketSyncs[other]?.isOn;
    };
    const leaving = synced.filter((it) => !isElsewhere(it));
    const isUsed = ({ day, tagIds, description, assignee }: StoredTicket) =>
      !!day || tagIds.length > 0 || !!description || !!assignee;
    const kept = leaving.filter(isUsed);
    const deleted = leaving.filter((it) => !isUsed(it));
    const stop: SyncStop = {
      deleted: deleted.length,
      kept: kept.length,
      synced: synced.length - leaving.length,
    };
    return { kept, deleted, stop };
  };
  const wait = (ms: number) =>
    new Promise<void>((resolve) => setTimeout(resolve, ms));

  // The search

  const comparable = (text: string) =>
    [...text].map((char) => char.normalize("NFD")[0].toLowerCase()).join("");
  const wordsOf = (query: string) =>
    comparable(query)
      .split(/[^\p{L}\p{N}]+/u)
      .filter(Boolean);
  /** `text` with the words that start with one of `words` marked: `null` if there's none. */
  const mark = (text: string, words: readonly string[]): string | null => {
    let isFound = false;
    const marked = text.replace(/[\p{L}\p{N}]+/gu, (word) => {
      if (!words.some((it) => comparable(word).startsWith(it))) return word;
      isFound = true;
      return `\u0002${word}\u0003`;
    });
    return isFound ? marked : null;
  };
  const hasAll = (text: string, words: readonly string[]) =>
    words.every((word) => mark(text, [word]) !== null);
  const excerpt = (marked: string): string => {
    const start = Math.max(0, marked.indexOf("\u0002") - 40);
    const cut = marked.slice(start, start + 180);
    return `${start > 0 ? "…" : ""}${cut}${start + 180 < marked.length ? "…" : ""}`;
  };

  // The team

  const countChanges = () => {
    const { sync, changes, conflicts } = content();
    sync.toPush = changes.filter(({ state }) => state === "toPush").length;
    sync.inReview = changes.filter(({ state }) => state === "inReview").length;
    sync.conflicts = conflicts.length;
  };
  const leaveTeam = (): string | null => {
    const active = content();
    const { proposal } = active.sync;
    const { team, members, teamNotes, sync, changes, conflicts } = newContent();
    Object.assign(active, {
      team,
      members,
      teamNotes,
      sync,
      changes,
      conflicts,
    });
    return proposal?.state === "open" ? proposal.url : null;
  };

  const handlers: Handlers = {
    // agenda
    search_calendar: ({ query }) => {
      const words = wordsOf(query);
      if (words.length === 0)
        return { tickets: [], notes: [], truncated: false };
      return {
        tickets: tickets().flatMap(({ id, day, title, ...ticket }) => {
          const description = ticket.description ?? "";
          if (!hasAll(`${title} ${description}`, words)) return [];
          const marked = mark(title, words);
          const inDescription = marked ? null : mark(description, words);
          return [
            {
              id,
              day,
              title: marked ?? title,
              excerpt: inDescription && excerpt(inDescription),
            },
          ];
        }),
        notes: content().notes.flatMap(({ day, content: text }) =>
          hasAll(text, words)
            ? [{ day, excerpt: excerpt(mark(text, words) ?? text) }]
            : [],
        ),
        truncated: false,
      };
    },
    search_palette: ({ query }) => {
      const words = wordsOf(query);
      if (words.length === 0)
        return { tickets: [], hasMoreTickets: false, notes: [] };
      const matches = tickets().flatMap((ticket) => {
        const { title, description, links } = ticket;
        const isByNotionId = links.some(({ snapshot }) => {
          const id = snapshot?.type === "notion_page" && snapshot.uniqueId;
          const typed = query.trim().toLowerCase();
          return (
            !!id &&
            [
              `${id.number}`,
              `${id.prefix}-${id.number}`.toLowerCase(),
            ].includes(typed)
          );
        });
        const isFound = hasAll(`${title} ${description ?? ""}`, words);
        if (!isByNotionId && !isFound) return [];
        const marked = mark(title, words);
        const inDescription = marked ? null : mark(description ?? "", words);
        const isCancelled = stateOf(ticket) === "cancelled";
        return [
          {
            ticket: shown(ticket),
            title: marked ?? title,
            excerpt: inDescription && excerpt(inDescription),
            isByNotionId,
            isCancelled,
            rank: isByNotionId ? 0 : ticket.completed || isCancelled ? 2 : 1,
          },
        ];
      });
      return {
        tickets: matches
          .toSorted((a, b) => a.rank - b.rank)
          .slice(0, 8)
          .map(({ rank: _, ...match }) => match),
        hasMoreTickets: matches.length > 8,
        notes: content()
          .notes.filter(({ content: text }) => hasAll(text, words))
          .slice(0, 4)
          .map(({ day, content: text }) => ({
            day,
            excerpt: excerpt(mark(text, words) ?? text),
          })),
      };
    },

    // planning
    list_sprints: () =>
      content()
        .sprints.toSorted((a, b) => a.startDay.localeCompare(b.startDay))
        .map(shownSprint),
    create_sprint: ({ sprint }) => {
      if (sprint.endDay < sprint.startDay) throw "It ends before it starts";
      const id = newId();
      content().sprints.push({
        ...sprint,
        name: named(sprint.name),
        id,
        syncTickets: false,
        notion: null,
      });
      return id;
    },
    update_sprint: ({ id, sprint }) => {
      if (sprint.endDay < sprint.startDay) throw "It ends before it starts";
      Object.assign(sprintOf(id), { ...sprint, name: named(sprint.name) });
      return null;
    },
    delete_sprint: ({ id }) => {
      sprintOf(id);
      const active = content();
      active.sprints = active.sprints.filter((it) => it.id !== id);
      for (const ticket of active.tickets)
        if (ticket.sprintId === id) ticket.sprintId = null;
      return null;
    },
    list_chantiers: () => byName(content().chantiers).map(shownChantier),
    create_chantier: ({ chantier }) => {
      const id = newId();
      content().chantiers.push({
        ...chantier,
        name: named(chantier.name),
        id,
        completedAt: null,
        notion: null,
        fromSprint: false,
        isDismissed: false,
      });
      return id;
    },
    update_chantier: ({ id, chantier }) => {
      const updated = chantierOf(id);
      const name = updated.notion ? updated.name : named(chantier.name);
      Object.assign(updated, { ...chantier, name });
      return null;
    },
    toggle_chantier: ({ id, completed }) => {
      chantierOf(id).completedAt = completed ? now() : null;
      return null;
    },
    delete_chantier: ({ id }) => {
      chantierOf(id);
      const active = content();
      active.chantiers = active.chantiers.filter((it) => it.id !== id);
      for (const ticket of active.tickets)
        if (ticket.chantierId === id) ticket.chantierId = null;
      return null;
    },
    get_notion_database: () => content().notionDatabase,
    find_notion_databases: ({ text }) => {
      const { databases, isComplete } = data.providers.databases;
      return {
        databases: databases.filter(({ title }) =>
          comparable(title).includes(comparable(text.trim())),
        ),
        isComplete,
      };
    },
    get_notion_database_columns: () => data.providers.databaseColumns,
    set_notion_database: ({ database }) => {
      const active = content();
      const { statuses, columns } = active.notionDatabase?.lastCheck ?? {};
      active.notionDatabase = {
        filters: null,
        suggests: false,
        suggestions: [],
        tickets: null,
        sprints: null,
        ...active.notionDatabase,
        database,
        lastCheck: {
          checkedAt: now(),
          statuses:
            statuses ?? data.providers.databaseColumns.status[0]?.options ?? [],
          columns: columns ?? [database.statusColumn],
        },
      };
      return null;
    },
    stop_notion_database: () => {
      const active = content();
      active.notionDatabase = null;
      for (const chantier of active.chantiers) chantier.notion = null;
      return null;
    },
    list_notion_chantiers: async ({ onRead }) => {
      const { chantiers } = content();
      const imported = chantiers.flatMap(({ notion }) =>
        notion?.page ? [notion.page] : [],
      );
      const isImported = (page: ChantierPage) =>
        chantiers.some(({ notion }) => notion?.pageId === page.pageId);
      const others = data.providers.otherPages.filter(
        (page) => !isImported(page),
      );
      onRead.onmessage(imported.length + others.length);
      const { lastCheck } = setup();
      return {
        statuses: lastCheck?.statuses ?? null,
        pages: [...others, ...imported].map((page, index) => {
          const same = chantiers.find(
            ({ name, notion }) => !notion && name === page.title,
          );
          return {
            page,
            isImported: isImported(page),
            sameName: same ? { id: same.id, name: same.name } : null,
            matchingTickets: index === 0 ? 3 : 0,
          };
        }),
        isComplete: true,
      };
    },
    import_notion_chantiers: ({ import: { picked, filters, suggests } }) => {
      const active = content();
      const colors = ["#05A2C2", "#F2858F", "#A3C93A", "#6E56CF"];
      for (const [index, { page, linkTo }] of picked.entries()) {
        const linked = linkTo && chantierOf(linkTo);
        const chantier: StoredChantier = linked || {
          id: newId(),
          name: "",
          description: null,
          color: colors[index % colors.length],
          completedAt: null,
          notion: null,
          fromSprint: false,
          isDismissed: false,
        };
        linkPage(chantier, page);
        if (!linked) active.chantiers.push(chantier);
      }
      const ids = picked.map(({ page }) => page.pageId);
      Object.assign(setup(), {
        filters,
        suggests,
        suggestions: setup().suggestions.filter(
          ({ pageId }) => !ids.includes(pageId),
        ),
      });
      return picked.length;
    },
    link_chantier: ({ id, url }) => {
      const { notion, label } = parseLink(url);
      if (!notion) throw "This isn't the address of a page in Notion";
      linkPage(chantierOf(id), {
        pageId: notion.id,
        title: label,
        status: setup().lastCheck?.statuses?.[0] ?? null,
        types: [],
        leads: [],
        dueDay: null,
        ticketCount: null,
        createdAt: now(),
        lastEditedAt: now(),
      });
      return null;
    },
    unlink_chantier: ({ id }) => {
      chantierOf(id).notion = null;
      return null;
    },
    keep_added_chantiers: ({ ids }) => {
      for (const id of ids) chantierOf(id).fromSprint = false;
      return null;
    },
    dismiss_added_chantiers: ({ ids, dismissed }) => {
      for (const id of ids) chantierOf(id).isDismissed = dismissed;
      return null;
    },
    refresh_chantiers: ({ force }) => {
      const { lastCheck } = content().notionDatabase ?? {};
      if (lastCheck && force) lastCheck.checkedAt = now();
      return { isRead: force, problem: data.providers.problems.notion };
    },
    get_sprint_setup_choices: ({ dataSourceId }) => {
      const { sprintChoices } = data.providers;
      return {
        ...sprintChoices,
        dataSourceId: dataSourceId ?? sprintChoices.dataSourceId,
      };
    },
    preview_notion_sprints: () => data.providers.foundSprints,
    set_notion_sprints: ({ setup: database }) => {
      setup().sprints = {
        database,
        lastCheck: { checkedAt: now(), hasColumns: true },
      };
      const { sprints } = content();
      const isNew = ({ name }: FoundSprint) =>
        !sprints.some((it) => it.name === name);
      for (const {
        name,
        startDay,
        endDay,
      } of data.providers.foundSprints.filter(isNew)) {
        const url = `https://www.notion.so/${name.replaceAll(" ", "-")}`;
        sprints.push({
          id: newId(),
          name,
          startDay,
          endDay,
          goal: null,
          syncTickets: false,
          notion: { url, isAvailable: true },
        });
      }
      return null;
    },
    stop_notion_sprints: () => {
      setup().sprints = null;
      const active = content();
      active.sprints = active.sprints.filter(
        ({ id, goal }) =>
          goal || active.tickets.some(({ sprintId }) => sprintId === id),
      );
      for (const sprint of active.sprints) {
        sprint.notion = null;
        sprint.syncTickets = false;
      }
      return null;
    },
    keep_sprint: ({ id }) => {
      sprintOf(id).notion = null;
      return null;
    },
    refresh_sprints: ({ reason }) => ({
      isRead: reason === "asked",
      problem: data.providers.problems.notion,
    }),
    dismiss_notion_suggestions: ({ pageIds }) => {
      const current = setup();
      current.suggestions = current.suggestions.filter(
        ({ pageId }) => !pageIds.includes(pageId),
      );
      return null;
    },

    // charts
    get_planning_chart: ({ scope }) => {
      const { statuses } = content().statuses;
      const isFinal = (id: string) =>
        statuses.some((it) => it.id === id && it.isFinished && !it.isCancelled);
      const isAlmost = (id: string) =>
        statuses.some((it) => it.id === id && it.isAlmostDone);
      return {
        recordedAt: new Date("2026-12-01T09:00:00Z"),
        statuses,
        tickets: tickets()
          .filter(isPlanned(scope))
          .map((ticket) => {
            const { id, title, notion, chantierId, dates } = ticket;
            const { createdAt, startedAt, links, people } = ticket;
            const state = stateOf(ticket);
            const name = statusOf(ticket);
            const completedAt =
              state === "completed"
                ? (dates.find((it) => isFinal(it.statusId))?.gotAt ??
                  ticket.completedAt)
                : null;
            return {
              id,
              title,
              notionId: notion ? (links[0]?.label ?? null) : null,
              people: content()
                .ticketPeople.filter((person) => people.includes(person.id))
                .map((person) => person.name),
              chantierId,
              isHere: true,
              state,
              weight: weightOf(ticket),
              isSynced: !!notion,
              statusId: notion
                ? (statuses.find((it) => it.name === name)?.id ?? null)
                : null,
              dates,
              createdAt,
              startedAt,
              completedAt,
              almostDoneAt:
                state === "completed" || state === "almostDone"
                  ? (dates.find((it) => isAlmost(it.statusId))?.gotAt ??
                    completedAt ??
                    startedAt)
                  : null,
              stays: [{ joinedAt: null, leftAt: null }],
            };
          }),
      };
    },

    // people, recap
    get_recap_people: () => content().teamPeople,
    list_ticket_people: ({ sprintId }) =>
      content()
        .ticketPeople.map((person) => ({
          ...person,
          tickets: tickets().filter(
            (it) =>
              sprintId !== null &&
              it.sprintId === sprintId &&
              it.people.includes(person.id),
          ).length,
        }))
        .sort((a, b) => b.tickets - a.tickets),
    list_people_tickets: ({ sprintId }) => {
      const groups = new Map<string, PeopleTickets>();
      for (const ticket of tickets()) {
        const { chantierId, assignee, notion, people } = ticket;
        const isInSprint = sprintId !== null && ticket.sprintId === sprintId;
        if (!chantierId && !isInSprint) continue;
        const values = {
          people: notion ? people : null,
          assignee,
          isSynced: !!notion,
          chantierId,
          isInSprint,
          state: stateOf(ticket),
          weight: weightOf(ticket),
        };
        const key = JSON.stringify(values);
        const count = (groups.get(key)?.count ?? 0) + 1;
        groups.set(key, { ...values, count });
      }
      return [...groups.values()];
    },
    list_recap_tickets: ({ sprintId }) => ({
      tickets: tickets()
        .filter((it) => sprintId !== null && it.sprintId === sprintId)
        .map((ticket) => {
          const state = stateOf(ticket);
          const statuses: Record<ProgressState, RecapStatus> = {
            completed: "done",
            almostDone: "inProgress",
            started: "inProgress",
            left: "toDo",
            cancelled: "cancelled",
          };
          const { id, title, chantierId, assignee, notion, people } = ticket;
          return {
            id,
            title,
            chantierId,
            status: statuses[state],
            isAlmostDone: state === "almostDone",
            weight: weightOf(ticket),
            assignee,
            page: notion
              ? { url: `https://www.notion.so/${notion.pageId}`, people }
              : null,
          };
        }),
      hasSynced: tickets().some(({ notion }) => notion),
    }),
    add_recap_person: ({ id }) => {
      const { teamPeople, ticketPeople } = content();
      const { name, isMe } = found(
        ticketPeople.find((it) => it.id === id),
        "person",
      );
      const member = teamPeople.missingMembers.find((it) => it.personId === id);
      teamPeople.missingMembers = teamPeople.missingMembers.filter(
        (it) => it !== member,
      );
      const githubLogin = member?.login ?? null;
      teamPeople.people.push({ id, name, isMe, githubLogin });
      return null;
    },
    remove_recap_person: ({ id }) => {
      const { teamPeople } = content();
      teamPeople.people = teamPeople.people.filter((it) => it.id !== id);
      return null;
    },
    move_recap_person: ({ id, before }) => {
      const { teamPeople } = content();
      const moved = found(
        teamPeople.people.find((it) => it.id === id),
        "person",
      );
      const others = teamPeople.people.filter((it) => it !== moved);
      const index = others.findIndex((it) => it.id === before);
      others.splice(index < 0 ? others.length : index, 0, moved);
      teamPeople.people = others;
      return null;
    },
    set_recap_member: ({ id, login }) => {
      for (const person of content().teamPeople.people) {
        if (person.id === id) person.githubLogin = login;
        else if (person.githubLogin === login) person.githubLogin = null;
      }
      const { teamPeople } = content();
      teamPeople.suggestions = teamPeople.suggestions.filter(
        (it) => it.login !== login,
      );
      return null;
    },

    // tickets
    list_tickets: ({ scope }) => tickets().filter(isPlanned(scope)).map(shown),
    list_tickets_by_ids: ({ ids }) =>
      tickets()
        .filter(({ id }) => ids.includes(id))
        .map(shown),
    list_tickets_between: ({ start, end }) =>
      tickets()
        .map(shown)
        .flatMap(withDay)
        .filter(isBetween(start, end))
        .sort((a, b) => a.day.localeCompare(b.day)),
    list_ticket_months: () => {
      const months = new Map<string, TicketMonth>();
      for (const { day, completed, estimate } of tickets().flatMap(withDay)) {
        const month = day.slice(0, 7);
        const counted = months.get(month) ?? {
          month,
          count: 0,
          completedCount: 0,
          estimatedMinutes: 0,
          estimatedPoints: 0,
        };
        counted.count += 1;
        if (completed) counted.completedCount += 1;
        if (estimate?.unit === "minutes")
          counted.estimatedMinutes += estimate.value;
        if (estimate?.unit === "points")
          counted.estimatedPoints += estimate.value;
        months.set(month, counted);
      }
      return [...months.values()].sort((a, b) =>
        b.month.localeCompare(a.month),
      );
    },
    create_ticket: ({
      planning,
      title,
      description,
      estimate,
      tagIds = [],
      assignee,
    }) =>
      shown(
        addTicket(title, planning, {
          description: description?.trim() ? description : null,
          estimate: estimate ?? null,
          tagIds: tagsAmong(tagIds),
          assignee: assignee ?? null,
        }),
      ),
    toggle_ticket: ({ id, completed }) => {
      complete(ticketOf(id), completed);
      return null;
    },
    delete_ticket: ({ id }) => {
      ticketOf(id).deletedAt = now();
      return null;
    },
    restore_ticket: ({ id, tagIds }) => {
      const { tickets: all, tags } = content();
      const ticket = all.find((it) => it.id === id);
      if (!ticket?.deletedAt) throw "This ticket isn't deleted";
      ticket.deletedAt = null;
      for (const tag of tags) if (tagIds.includes(tag.id)) tag.deletedAt = null;
      return null;
    },
    update_ticket: ({ params }) => {
      const { id, title, completed, started, tagIds, ...rest } = params;
      const ticket = ticketOf(id);
      if (title !== undefined) {
        if (!title.trim()) throw "A title is needed";
        ticket.title = title.trim();
      }
      if (completed !== undefined) complete(ticket, completed);
      if (started !== undefined)
        ticket.startedAt = started ? (ticket.startedAt ?? now()) : null;
      if (tagIds) ticket.tagIds = tagsAmong(tagIds);
      const changes = Object.entries(rest).filter(
        ([, value]) => value !== undefined,
      );
      Object.assign(ticket, Object.fromEntries(changes), { updatedAt: now() });
      return null;
    },
    move_tickets: ({ ids, day }) => {
      for (const ticket of ids.map(ticketOf)) ticket.day = day;
      return null;
    },
    move_tickets_to_sprint: ({ ids, sprintId }) => {
      if (sprintId) sprintOf(sprintId);
      for (const ticket of ids.map(ticketOf)) ticket.sprintId = sprintId;
      const { sprintOffers } = content();
      for (const [id, offered] of Object.entries(sprintOffers))
        sprintOffers[id] = offered.filter((it) => !ids.includes(it));
      return null;
    },
    move_tickets_to_chantier: ({ ids, chantierId }) => {
      if (chantierId) chantierOf(chantierId);
      for (const ticket of ids.map(ticketOf)) ticket.chantierId = chantierId;
      return null;
    },
    list_matching_tickets: ({ chantierId }) => {
      const ids = content().matchingTickets[chantierId] ?? [];
      return tickets()
        .filter((it) => ids.includes(it.id) && !it.chantierId)
        .map(shown);
    },
    refuse_matching_tickets: ({ ids, chantierId }) => {
      const { matchingTickets } = content();
      matchingTickets[chantierId] = (matchingTickets[chantierId] ?? []).filter(
        (id) => !ids.includes(id),
      );
      return null;
    },
    list_sprint_offers: () =>
      content().sprints.flatMap(({ id: sprintId }) => {
        const ids = content().sprintOffers[sprintId] ?? [];
        const offered = tickets().filter(
          (it) => ids.includes(it.id) && it.sprintId !== sprintId,
        );
        return offered.length > 0
          ? [{ sprintId, tickets: offered.map(shown) }]
          : [];
      }),
    list_left_tickets: ({ sprintId }) => leftIn(sprintOf(sprintId)).map(shown),
    refuse_sprint_offer: ({ ids, sprintId }) => {
      const { sprintOffers } = content();
      sprintOffers[sprintId] = (sprintOffers[sprintId] ?? []).filter(
        (id) => !ids.includes(id),
      );
      return null;
    },
    reorder_ticket: ({ id, targetId, placement }) => {
      const moved = ticketOf(id);
      ticketOf(targetId);
      if (id === targetId) return null;
      const active = content();
      const others = active.tickets.filter((it) => it !== moved);
      const index = others.findIndex((it) => it.id === targetId);
      others.splice(placement === "before" ? index : index + 1, 0, moved);
      active.tickets = others;
      renumber();
      return null;
    },
    set_ticket_estimate: ({ id, estimate }) => {
      ticketOf(id).estimate = estimate ?? null;
      return null;
    },
    set_ticket_description: ({ id, description }) => {
      const stored = description.trim() ? description : null;
      ticketOf(id).description = stored;
      return stored;
    },
    set_ticket_tags: ({ ticketId, tagIds }) => {
      ticketOf(ticketId).tagIds = tagsAmong(tagIds);
      return null;
    },

    // tickets/bulkEdit
    get_bulk_edit: () => content().bulkEdit,
    set_bulk_edit: ({ edit }) => {
      content().bulkEdit = edit;
      return null;
    },
    get_sprint_column: () => content().sprintColumn,
    preview_sprint_change: ({ ticketIds, sprintId: to }) =>
      ticketIds.map((ticketId) => {
        const { sprintId } = ticketOf(ticketId);
        const ids = sprintId ? [sprintId] : [];
        const isOver = (id: UUID) => id !== to && sprintOf(id).endDay < today();
        return {
          ticketId,
          ended: ids.filter(isOver),
          open: ids.filter((id) => !isOver(id)),
          canLeave: false,
        };
      }),
    change_notion_ticket: async ({ ticketId, option, sprint }) => {
      await wait(150);
      const ticket = ticketOf(ticketId);
      const { snapshot } =
        ticket.links.find(
          ({ notion }) => notion?.id === ticket.notion?.pageId,
        ) ?? {};
      if (snapshot?.type !== "notion_page") return { kind: "gone" };
      if (option) {
        const schema = data.providers.columns.columns.find(
          ({ propertyId }) => propertyId === option.columnId,
        );
        const to = schema?.options.find(({ id }) => id === option.optionId);
        const column = snapshot.columns?.find(
          ({ propertyId }) => propertyId === option.columnId,
        );
        if (!to || !column) return { kind: "missing" };
        column.value = {
          kind: schema?.kind === "select" ? "select" : "status",
          option: to,
        };
        if (snapshot.status && option.columnId === "status") {
          const { statuses } = content().statuses;
          const isDone = statuses.some(
            ({ id, isFinished }) => id === to.id && isFinished,
          );
          snapshot.status = {
            name: to.name,
            color: to.color,
            group: isDone ? "complete" : "in_progress",
          };
          complete(ticket, isDone);
        }
      }
      if (sprint) ticket.sprintId = sprint.sprintId;
      return { kind: "updated" };
    },

    // tickets/links
    parse_link: ({ url }) => parseLink(url),
    add_ticket_links: ({ ticketId, urls }) =>
      addLinks(ticketOf(ticketId), urls),
    create_ticket_from_link: ({ planning, url, title }) => {
      const ticket = addTicket(title ?? parseLink(url).label, planning);
      addLinks(ticket, [url]);
      return shown(ticket);
    },
    preview_link: ({ url }) => {
      const link = parseLink(url);
      return { link, snapshot: snapshotOf(link) };
    },
    remove_ticket_link: ({ id }) => {
      for (const ticket of tickets())
        ticket.links = ticket.links.filter((it) => it.id !== id);
      return null;
    },
    refresh_links: ({ force }) => {
      let refreshed = 0;
      for (const { links } of tickets())
        for (const link of links) {
          const snapshot = snapshotOf(link);
          if (link.fetchedAt ? !force : !snapshot) continue;
          if (snapshot) link.snapshot = snapshot;
          link.fetchedAt = now();
          refreshed += 1;
        }
      return { refreshed, problems: data.providers.problems };
    },
    refresh_link: () => ({ refreshed: 1, problems: data.providers.problems }),
    list_notion_done_rules: () => content().doneRules,
    set_notion_done_rule: ({ rule }) => {
      const active = content();
      const saved = { ...rule, updatedAt: now() };
      active.doneRules = [
        ...active.doneRules.filter(
          (it) => it.dataSourceId !== rule.dataSourceId,
        ),
        saved,
      ];
      return saved;
    },
    delete_notion_done_rule: ({ dataSourceId }) => {
      const active = content();
      const { length } = active.doneRules;
      active.doneRules = active.doneRules.filter(
        (it) => it.dataSourceId !== dataSourceId,
      );
      return active.doneRules.length < length;
    },
    get_notion_columns: ({ dataSourceId }) => {
      const known = content().doneRules.find(
        (it) => it.dataSourceId === dataSourceId,
      );
      const { title, columns } = data.providers.columns;
      return { title: known?.databaseTitle ?? title, columns };
    },

    // tickets/sync
    get_ticket_setup_choices: ({ dataSourceId }) => {
      const { ticketChoices } = data.providers;
      return {
        ...ticketChoices,
        dataSourceId: dataSourceId ?? ticketChoices.dataSourceId,
      };
    },
    set_ticket_setup: ({ setup: picked }) => {
      setup().tickets = picked;
      return null;
    },
    read_sprint_teams: async ({ onRead }) => {
      onRead.onmessage(data.providers.ready.count);
      return data.providers.teamChoices;
    },
    read_tickets_to_sync: async ({ scope, setup: picked, onRead }) => {
      onRead.onmessage(data.providers.ready.count);
      setup().tickets = picked;
      const { ready } = data.providers;
      return scope.kind === "sprint" ? ready : { ...ready, newChantiers: [] };
    },
    start_ticket_sync: ({ scope }) => {
      setSynced(scope, true);
      return null;
    },
    count_ticket_sync_stop: ({ scope }) => departures(scope).stop,
    stop_ticket_sync: ({ scope }) => {
      const { kept, deleted, stop } = departures(scope);
      for (const ticket of kept) ticket.notion = null;
      for (const ticket of deleted) ticket.deletedAt = now();
      setSynced(scope, false);
      return stop;
    },
    restore_synced_tickets: ({ scope }) => {
      const sync = found(content().ticketSyncs[scope.id], scope.kind);
      const { deleted } = sync;
      sync.deleted = 0;
      return deleted;
    },
    get_ticket_sync: ({ scope }) =>
      content().ticketSyncs[scope.id] ?? {
        isOn: false,
        checkedAt: null,
        deleted: 0,
        unavailable: 0,
        continued: 0,
        isOver: false,
        teams: null,
        elsewhere: [],
      },
    refresh_synced_tickets: ({ scope, force }) => {
      const { problems, obstacle } = data.providers;
      const sync = content().ticketSyncs[scope.id];
      const isRead = force && !problems.notion && !obstacle;
      if (sync && isRead) sync.checkedAt = now();
      return {
        isRead,
        problem: problems.notion,
        obstacle: obstacle ?? undefined,
        left: { deleted: 0, kept: 0 },
      };
    },
    get_ticket_statuses: () => content().statuses,
    arrange_ticket_statuses: ({
      arrangement,
      almostDone,
      cancelled,
      dates,
    }) => {
      const { statuses } = content();
      statuses.isArranged = arrangement !== null;
      if (arrangement) {
        const { order, hidden } = arrangement;
        statuses.statuses.sort(
          (a, b) => order.indexOf(a.id) - order.indexOf(b.id),
        );
        for (const status of statuses.statuses)
          status.isHidden = hidden.includes(status.id);
      }
      if (almostDone)
        for (const status of statuses.statuses)
          status.isAlmostDone = almostDone.includes(status.id);
      if (cancelled)
        for (const status of statuses.statuses)
          status.isCancelled = cancelled.includes(status.id);
      for (const status of statuses.statuses)
        if (dates && status.id in dates) status.dateColumnId = dates[status.id];
      return null;
    },

    // workspaces
    list_workspaces: () => byName(data.workspaces),
    get_active_workspace: () => activeWorkspace() ?? null,
    create_workspace: ({ name, path }) => addWorkspace(name, path),
    import_workspace: ({ name, path }) => addWorkspace(name, path),
    switch_to_workspace: ({ id }) => {
      const workspace = workspaceOf(id);
      if (!workspace.available) throw "Its database can't be opened";
      return activate(workspace);
    },
    rename_workspace: ({ id, name }) =>
      Object.assign(workspaceOf(id), { name: named(name) }),
    remove_workspace: ({ id, deleteBackups }) => {
      workspaceOf(id);
      data.workspaces = data.workspaces.filter((it) => it.id !== id);
      if (deleteBackups)
        data.backups = data.backups.filter((it) => it.workspaceId !== id);
      return null;
    },

    // workspaces/backups
    list_workspace_backups: ({ workspaceId }) =>
      data.backups
        .filter((it) => it.workspaceId === workspaceId)
        .sort((a, b) => b.createdAt.getTime() - a.createdAt.getTime()),
    create_workspace_backup: ({ workspaceId }) => {
      const workspace = workspaceOf(workspaceId);
      workspace.lastBackupAt = now();
      const id = newId();
      const backup = {
        id,
        workspaceId,
        path: `/Users/nora/Library/Application Support/todai/backups/${id}.sqlite3`,
        kind: "manual",
        available: true,
        previousSchema: false,
        size: 1_702_000,
        createdAt: now(),
      } as const;
      data.backups.push(backup);
      return backup;
    },
    delete_workspace_backup: ({ id }) => {
      data.backups = data.backups.filter((it) => it.id !== id);
      return null;
    },
    export_workspace: () => null,
    open_workspace_backups_folder: () => null,
    restore_workspace_backup: ({ id }) => {
      const { workspaceId } = found(
        data.backups.find((it) => it.id === id),
        "backup",
      );
      return Object.assign(workspaceOf(workspaceId), { available: true });
    },
    restore_workspace_backup_as_new: ({ name, path }) =>
      addWorkspace(name, path),
    set_workspace_auto_backup: ({ workspaceId, autoBackup, autoBackupKeep }) =>
      Object.assign(workspaceOf(workspaceId), { autoBackup, autoBackupKeep }),

    // tags
    list_tags: () =>
      byName(content().tags.filter(isKept)).map((tag) => ({
        ...tag,
        linkedTicketsCount: tickets().filter(({ tagIds }) =>
          tagIds.includes(tag.id),
        ).length,
      })),
    create_tag: ({ name, color }) => {
      const tag: Tag = {
        id: newId(),
        name: named(name),
        color,
        createdAt: now(),
        updatedAt: now(),
        deletedAt: null,
      };
      content().tags.push(tag);
      return tag;
    },
    update_tag: ({ id, name, color }) => {
      const tag = found(
        content().tags.find((it) => it.id === id),
        "tag",
      );
      if (name !== undefined) tag.name = named(name);
      if (color !== undefined) tag.color = color;
      return tag;
    },
    delete_tag: ({ id }) => {
      const tag = found(
        content().tags.find((it) => it.id === id),
        "tag",
      );
      tag.deletedAt = now();
      return null;
    },

    // integrations
    get_gh_status: () => data.providers.gh,
    connect_github: ({ workspaceId, login }) =>
      Object.assign(workspaceOf(workspaceId), {
        githubLogin: login,
        githubAttention: undefined,
      }),
    disconnect_github: ({ workspaceId }) =>
      Object.assign(workspaceOf(workspaceId), {
        githubLogin: null,
        githubAttention: undefined,
      }),
    get_github_api_status: () => data.providers.github,
    connect_notion: ({ workspaceId, token }) => {
      const { account } = data.providers.notion;
      if (!account || token.includes("refused"))
        return { kind: "not_connected", problem: { kind: "token_refused" } };
      const workspace = Object.assign(workspaceOf(workspaceId), {
        notion: account,
        notionAttention: undefined,
      });
      return { kind: "connected", workspace };
    },
    disconnect_notion: ({ workspaceId }) =>
      Object.assign(workspaceOf(workspaceId), {
        notion: undefined,
        notionAttention: undefined,
      }),
    get_notion_api_status: () => data.providers.notion,
    set_workspace_links_behaviors: ({ workspaceId, ...behaviors }) =>
      Object.assign(workspaceOf(workspaceId), behaviors),

    // notes
    get_note: ({ day }) =>
      content().notes.find((note) => note.day === day) ?? null,
    list_notes_between: ({ start, end }) =>
      content()
        .notes.filter(isBetween(start, end))
        .sort((a, b) => a.day.localeCompare(b.day)),
    list_team_notes_between: ({ start, end }) =>
      content()
        .teamNotes.filter(isBetween(start, end))
        .sort(
          (a, b) =>
            a.day.localeCompare(b.day) || a.author.localeCompare(b.author),
        ),
    list_note_months: () => {
      const { notes, teamNotes } = content();
      const months = [...notes, ...teamNotes].map(({ day }) => day.slice(0, 7));
      return [...new Set(months)].sort().reverse();
    },
    save_note: ({ day, content: text }) => {
      const active = content();
      const note = active.notes.find((it) => it.day === day);
      if (!text.trim()) {
        active.notes = active.notes.filter((it) => it !== note);
        return null;
      }
      if (note) {
        if (note.content !== text) note.updatedAt = now();
        note.content = text;
        return note;
      }
      const added = {
        day,
        content: text,
        shared: false,
        createdAt: now(),
        updatedAt: now(),
      };
      active.notes.push(added);
      return added;
    },
    set_note_shared: ({ day, shared }) => {
      const note = content().notes.find((it) => it.day === day);
      return note ? Object.assign(note, { shared }) : null;
    },
    is_note_published: ({ day }) =>
      day < today() &&
      content().notes.some((it) => it.day === day && it.shared),

    // team
    // Asked even when its database can't be opened
    get_team: () => data.contents[activeWorkspace()?.id ?? ""]?.team ?? null,
    list_team_members: () =>
      content().members.toSorted((a, b) => a.login.localeCompare(b.login)),
    get_shared_scope: () => {
      const { sprints, chantiers, tags } = content();
      return {
        tickets: tickets().length,
        sprints: sprints.length,
        chantiers: chantiers.length,
        tags: tags.length,
      };
    },
    check_team_repository: ({ repository, branch }) => {
      const [owner, name] = repository
        .replace(/^https?:\/\/github\.com\//, "")
        .split("/");
      if (!owner || !name) throw "This isn't a repository of GitHub";
      const checked = data.providers.repository;
      return { ...checked, owner, name, branch: branch ?? checked.branch };
    },
    create_team: ({ name, location, merge }) => {
      const active = content();
      const login = found(
        activeWorkspace()?.githubLogin ?? undefined,
        "account",
      );
      const url = `https://github.com/${location.owner}/${location.name}/pull/1`;
      active.team = {
        name: named(name),
        location,
        login,
        creationUrl: merge ? null : url,
      };
      active.members = [{ login, githubId: 9_000_001, name: "Nora Lind" }];
      active.sync = { ...active.sync, lastPulledAt: now() };
      return { url: merge ? null : url, refusal: null };
    },
    join_team: ({ name, path, location }) => {
      const login = activeWorkspace()?.githubLogin ?? "nora-lind";
      const team = { name, location, login, creationUrl: null };
      const members = [{ login, githubId: 9_000_001, name: "Nora Lind" }];
      const workspace = addWorkspace(name, path, {
        ...newContent(),
        team,
        members,
      });
      return Object.assign(workspace, { githubLogin: login });
    },
    move_team: ({ location }) => {
      const { team } = content();
      found(team ?? undefined, "team").location = location;
      return null;
    },
    confirm_team_account: () => {
      const { team } = content();
      const login = found(
        activeWorkspace()?.githubLogin ?? undefined,
        "account",
      );
      found(team ?? undefined, "team").login = login;
      return null;
    },
    leave_team: () => leaveTeam(),
    get_sync_status: () => {
      const { team, sync } = content();
      return team && sync;
    },
    pull_team: () => {
      const { sync } = content();
      sync.lastPulledAt = now();
      return { changed: 4, conflicts: sync.conflicts };
    },
    preview_push: () => content().changes,
    push_team: ({ merge }) => {
      const active = content();
      const { changes, conflicts, sync } = active;
      if (conflicts.length > 0)
        return { kind: "conflicts", count: conflicts.length };
      const files = changes.length;
      if (files === 0) return { kind: "nothingToPush" };
      const url = "https://github.com/harbor-labs/planning/pull/32";
      active.changes = merge
        ? []
        : changes
            .filter(({ state }) => state !== "undone")
            .map((change) => ({ ...change, state: "inReview" }));
      sync.proposal = merge ? null : { state: "open", url, isOutdated: false };
      countChanges();
      return merge
        ? { kind: "merged", files }
        : { kind: "proposed", files, url, refusal: null };
    },
    list_team_conflicts: () => content().conflicts,
    resolve_team_conflict: ({ path, field }) => {
      const active = content();
      active.conflicts = active.conflicts.filter(
        (it) => it.path !== path || it.field !== field,
      );
      countChanges();
      return null;
    },
    discard_team_changes: () => {
      const active = content();
      active.changes = [];
      active.sync.proposal = null;
      countChanges();
      return null;
    },
  };

  /** What the application asks to Tauri itself. */
  const plugins: Record<string, (args: Record<string, unknown>) => unknown> = {
    "event|listen": () => newId(),
    "event|unlisten": () => null,
    "event|emit": () => null,
    "window|set_theme": () => null,
    "window|theme": () => "dark",
    "window|close": () => null,
    "window|destroy": () => null,
    "opener|open_url": () => null,
    "opener|open_path": () => null,
    "opener|reveal_item_in_dir": () => null,
    "dialog|save": () => "/Users/nora/Documents/todai/copy.sqlite3",
    "dialog|open": () => "/Users/nora/Documents/todai/former.sqlite3",
  };

  /** As through Rust: neither shares its objects with the other, but for the `Channel`s that the answers go through. */
  const copyOf = (value: unknown) =>
    value === undefined ? null : JSON.parse(JSON.stringify(value));
  const copyArgs = (args: Record<string, unknown>) =>
    Object.fromEntries(
      Object.entries(args)
        .filter(([, value]) => value !== undefined)
        .map(([key, value]) => [
          key,
          value && typeof value === "object" && "onmessage" in value
            ? value
            : copyOf(value),
        ]),
    );

  const answer = async (name: string, args: Record<string, unknown>) => {
    const plugin = name.startsWith("plugin:")
      ? plugins[name.slice("plugin:".length)]
      : undefined;
    if (plugin) return copyOf(plugin(args));
    if (!Object.hasOwn(handlers, name)) {
      backend.unknown.push(name);
      throw `The simulated backend doesn't know the command ${name}`;
    }
    const command = name as CommandName;
    const failure = backend.failing[command];
    if (failure !== undefined) throw failure;
    const handler = handlers[command] as (
      args: Record<string, unknown>,
    ) => unknown;
    return copyOf(await handler(args));
  };

  const invoke = async (name: string, given: Record<string, unknown> = {}) => {
    const args = copyArgs(given);
    backend.calls.push({ name, args });
    const isPending =
      backend.pending === "all"
        ? Object.hasOwn(handlers, name)
        : backend.pending.some((it) => it === name);
    if (isPending) return new Promise(() => {});
    backend.inFlight += 1;
    try {
      return await answer(name, args);
    } finally {
      backend.inFlight -= 1;
    }
  };

  let callbacks = 0;
  Object.assign(window, {
    __TAURI_INTERNALS__: {
      metadata: {
        currentWindow: { label: "main" },
        currentWebview: { label: "main", windowLabel: "main" },
      },
      transformCallback: () => {
        callbacks += 1;
        return callbacks;
      },
      unregisterCallback: () => {},
      invoke,
    },
    __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener: () => {} },
  });
};
