import type { UUID } from "node:crypto";
import type { ChartTicket } from "../../../src/lib/domains/charts/model/types";
import type {
  NotionName,
  NotionOption,
} from "../../../src/lib/domains/planning/model/notionTypes";
import type {
  Chantier,
  Progress,
  Sprint,
} from "../../../src/lib/domains/planning/model/types";
import type {
  Check,
  Checks,
  IssueSnapshot,
  LinkFetchError,
  NotionPageSnapshot,
  PullRequestSnapshot,
  RelatedItem,
  StatusGroup,
  TicketLink,
} from "../../../src/lib/domains/tickets/links/model/types";
import type { Ticket } from "../../../src/lib/domains/tickets/model/types";
import type { TicketStatus } from "../../../src/lib/domains/tickets/sync/model/types";

/** When the simulated application is opened: a Wednesday. */
export const NOW = new Date("2026-12-16T10:00:00Z");
export const TODAY = "2026-12-16";

export const at = (day: string, time = "09:00"): Date =>
  new Date(`${day}T${time}:00Z`);
export const minutesAgo = (minutes: number): Date =>
  new Date(NOW.getTime() - minutes * 60_000);

const KINDS = {
  workspace: 1,
  tag: 2,
  sprint: 3,
  chantier: 4,
  ticket: 5,
  link: 6,
  backup: 7,
} as const;

/** Always the same ones, for the pages to have an address that doesn't change. */
export const idOf = (kind: keyof typeof KINDS, number: number): UUID =>
  `0194a0c0-000${KINDS[kind]}-7000-8000-${String(number).padStart(12, "0")}`;

/** As the ID of a page in the URL of Notion. */
export const pageIdOf = (number: number): string =>
  number.toString(16).padStart(32, "c0ffee00");

let links = 0;
let tickets = 0;
let pages = 0;

/** For the data to be the same each time that it's created. */
export const restart = () => {
  links = 0;
  tickets = 0;
  pages = 0;
};

/** A link before it's on a ticket. */
type NewLink = Omit<TicketLink, "id" | "ticketId" | "createdAt">;

const OWNER = "harbor-labs";
const repoUrl = (repo: string) => `https://github.com/${OWNER}/${repo}`;

const run = (
  name: string,
  outcome: Check["outcome"],
  workflow = "Tests",
): Check => ({ name, workflow, outcome, startedAt: minutesAgo(24) });

export const CHECKS: Record<"passed" | "failed" | "running", Checks> = {
  passed: {
    state: "success",
    passed: 4,
    failed: 0,
    running: 0,
    skipped: 0,
    runs: [
      run("Unit tests", "passed"),
      run("Types", "passed"),
      run("Lint", "passed", "Quality"),
      run("Build for macOS", "passed", "Release"),
    ],
  },
  failed: {
    state: "failure",
    passed: 2,
    failed: 1,
    running: 0,
    skipped: 1,
    runs: [
      run("Unit tests", "failed"),
      run("Types", "passed"),
      run("Lint", "passed", "Quality"),
      run("Build for macOS", "skipped", "Release"),
    ],
  },
  running: {
    state: "pending",
    passed: 1,
    failed: 0,
    running: 2,
    skipped: 0,
    runs: [
      run("Unit tests", "running"),
      run("Types", "passed"),
      run("Build for macOS", "running", "Release"),
    ],
  },
};

export const pull = (
  repo: string,
  number: number,
  title: string,
  values: Partial<PullRequestSnapshot> = {},
): NewLink => ({
  kind: "github_pull",
  url: `${repoUrl(repo)}/pull/${number}`,
  label: `${repo}#${number}`,
  github: { owner: OWNER, repo, number },
  fetchedAt: minutesAgo(12),
  snapshot: {
    type: "pull_request",
    title,
    state: "open",
    isDraft: false,
    additions: 184,
    deletions: 37,
    changedFiles: 9,
    headRef: "offline-queue",
    baseRef: "main",
    author: "milo-arden",
    updatedAt: minutesAgo(95),
    closes: [],
    ...values,
  },
});

export const issue = (
  repo: string,
  number: number,
  title: string,
  values: Partial<IssueSnapshot> = {},
): NewLink => ({
  kind: "github_issue",
  url: `${repoUrl(repo)}/issues/${number}`,
  label: `${repo}#${number}`,
  github: { owner: OWNER, repo, number },
  fetchedAt: minutesAgo(12),
  snapshot: {
    type: "issue",
    title,
    state: "open",
    author: "ines-calder",
    updatedAt: minutesAgo(60 * 26),
    assignees: ["nora-lind"],
    labels: [
      { name: "bug", color: "#d73a4a" },
      { name: "sync", color: "#1d76db" },
    ],
    comments: 4,
    closedBy: [],
    ...values,
  },
});

export const related = (
  { kind, url, label, github }: NewLink,
  title: string,
  state: RelatedItem["state"],
): RelatedItem => ({ kind, url, label, github, title, state });

export const web = (url: string): NewLink => ({
  kind: "url",
  url,
  label: new URL(url).hostname,
});

/** A link whose provider had nothing to tell. */
export const refused = (link: NewLink, fetchError: LinkFetchError): NewLink => {
  const { snapshot: _, ...rest } = link;
  return { ...rest, fetchError };
};

export const notionPage = (
  title: string,
  values: Partial<NotionPageSnapshot> = {},
): NewLink => {
  pages += 1;
  const id = pageIdOf(0x9000 + pages);
  const { uniqueId } = values;
  return {
    kind: "notion",
    url: `https://www.notion.so/${title.replace(/\W+/g, "-")}-${id}`,
    label: uniqueId ? `${uniqueId.prefix}-${uniqueId.number}` : title,
    notion: { id },
    fetchedAt: minutesAgo(12),
    snapshot: {
      type: "notion_page",
      title,
      assignees: [],
      tags: [],
      lastEditedAt: minutesAgo(180),
      inTrash: false,
      ...values,
    },
  };
};

export const notionDatabase = (title: string, icon: string): NewLink => {
  pages += 1;
  const id = pageIdOf(0x9000 + pages);
  return {
    kind: "notion",
    url: `https://www.notion.so/${id}`,
    label: title,
    notion: { id },
    fetchedAt: minutesAgo(12),
    snapshot: {
      type: "notion_database",
      title,
      icon,
      lastEditedAt: minutesAgo(600),
      inTrash: false,
    },
  };
};

/** A ticket, with what only some pages tell of it. */
export type StoredTicket = Ticket & {
  /** Who has it in Notion, if it's synced. */
  people: string[];
  /** When it got its statuses there. */
  dates: ChartTicket["dates"];
};

type TicketValues = Partial<Omit<StoredTicket, "links">> & {
  links?: NewLink[];
};

export const ticket = (
  title: string,
  { links: newLinks = [], ...values }: TicketValues = {},
): StoredTicket => {
  tickets += 1;
  const id = values.id ?? idOf("ticket", tickets);
  const createdAt = values.createdAt ?? at(values.day ?? "2026-12-08", "08:30");
  return {
    day: null,
    sprintId: null,
    chantierId: null,
    assignee: null,
    title,
    description: null,
    completed: false,
    position: String(tickets).padStart(6, "0"),
    estimate: null,
    updatedAt: createdAt,
    completedAt: null,
    deletedAt: null,
    urgent: false,
    startedAt: null,
    tagIds: [],
    people: [],
    dates: [],
    ...(values.completed && {
      completedAt: at(values.day ?? "2026-12-10", "16:20"),
    }),
    ...values,
    id,
    createdAt,
    links: newLinks.map((link) => {
      links += 1;
      return { ...link, id: idOf("link", links), ticketId: id, createdAt };
    }),
  };
};

/** The statuses of the tickets in Notion. */
export const STATUSES = {
  toDo: { id: "st-todo", name: "To do", color: "gray" },
  doing: { id: "st-doing", name: "In progress", color: "blue" },
  review: { id: "st-review", name: "In review", color: "purple" },
  ready: { id: "st-ready", name: "Ready to release", color: "yellow" },
  released: { id: "st-released", name: "Released", color: "green" },
  dropped: { id: "st-dropped", name: "Dropped", color: "red" },
} as const satisfies Record<string, NotionOption>;
export type StatusKey = keyof typeof STATUSES;

const GROUPS: Record<StatusKey, StatusGroup> = {
  toDo: "to_do",
  doing: "in_progress",
  review: "in_progress",
  ready: "in_progress",
  released: "complete",
  dropped: "complete",
};

/** The date columns of the tickets in Notion, by the status that they're for. */
const STATUS_DATES: Partial<Record<StatusKey, NotionName>> = {
  doing: { id: "dt-doing", name: "Date in progress" },
  review: { id: "dt-review", name: "Date review" },
  ready: { id: "dt-ready", name: "Date ready to release" },
  released: { id: "dt-released", name: "Date released" },
};

export const dateColumns = (): NotionName[] => [
  ...Object.values(STATUS_DATES),
  { id: "dt-due", name: "Due" },
];

export const ticketStatuses = (): TicketStatus[] =>
  Object.entries(STATUSES).map(([key, status]) => ({
    ...status,
    isHidden: status === STATUSES.dropped,
    isFinished: status === STATUSES.released || status === STATUSES.dropped,
    isAlmostDone: status === STATUSES.ready,
    isCancelled: status === STATUSES.dropped,
    dateColumnId: STATUS_DATES[key as StatusKey]?.id ?? null,
    isDateColumnMissing: false,
  }));

export const PRIORITIES: NotionOption[] = [
  { id: "pr-high", name: "High", color: "red" },
  { id: "pr-normal", name: "Normal", color: "default" },
  { id: "pr-low", name: "Low", color: "brown" },
];

/** Those who have tickets in Notion. */
export const PEOPLE = {
  nora: { id: "np-nora", name: "Nora Lind" },
  milo: { id: "np-milo", name: "Milo Arden" },
  ines: { id: "np-ines", name: "Ines Calder" },
  tobias: { id: "np-tobias", name: "Tobias Renn" },
  yuki: { id: "np-yuki", name: "Yuki Halloran" },
  piet: { id: "np-piet", name: "Piet Osman" },
} as const;
export type PersonKey = keyof typeof PEOPLE;

/** They're reached one after the other, some days apart. */
const datesUntil = (status: StatusKey, number: number, completedAt: Date) => {
  const steps = Object.keys(STATUS_DATES) as StatusKey[];
  const reached = steps.slice(0, steps.indexOf(status) + 1);
  const last =
    status === "released" ? completedAt : minutesAgo((number % 17) * 24 * 60);
  return reached.map((step, index) => {
    const days = (reached.length - 1 - index) * (1 + (number % 3));
    return {
      statusId: STATUSES[step].id,
      gotAt: new Date(last.getTime() - days * 24 * 60 * 60_000),
    };
  });
};

/** A ticket synced with a page of Notion. */
export const synced = (
  title: string,
  status: StatusKey,
  {
    who = [],
    points,
    links: others = [],
    ...values
  }: TicketValues & { who?: PersonKey[]; points?: number } = {},
): StoredTicket => {
  const number = 300 + tickets;
  const completed = GROUPS[status] === "complete";
  const page = notionPage(title, {
    uniqueId: { prefix: "HAR", number },
    status: {
      name: STATUSES[status].name,
      color: STATUSES[status].color,
      group: GROUPS[status],
    },
    assignees: who.map((key) => PEOPLE[key].name),
    tags: [{ name: "App", color: "blue" }],
    database: { dataSourceId: "ds-tickets", title: "Tickets" },
    synced: { personIds: who.map((key) => PEOPLE[key].id) },
    columns: [
      {
        propertyId: "status",
        name: "Status",
        value: { kind: "status", option: STATUSES[status] },
      },
      {
        propertyId: "priority",
        name: "Priority",
        value: { kind: "select", option: PRIORITIES[number % 3] },
      },
    ],
  });
  return ticket(title, {
    completed,
    ...(completed && { completedAt: at("2026-12-10", "15:00") }),
    ...(GROUPS[status] !== "to_do" && { startedAt: at("2026-12-08", "14:00") }),
    ...(points && { estimate: { unit: "points", value: points } }),
    ...values,
    people: who.map((key) => PEOPLE[key].id),
    dates: datesUntil(
      status,
      number,
      values.completedAt ?? at("2026-12-10", "15:00"),
    ),
    notion: {
      pageId: page.notion?.id ?? "",
      decides: { progress: true, estimate: true },
      isPlaced: !!values.sprintId,
    },
    links: [
      { ...page, fromNotion: true },
      ...others.map((link) => ({ ...link, fromNotion: true })),
    ],
  });
};

/** Their progress is told from their tickets. */
export type StoredSprint = Omit<Sprint, keyof Progress | "leftCount">;
export type StoredChantier = Omit<Chantier, keyof Progress>;
