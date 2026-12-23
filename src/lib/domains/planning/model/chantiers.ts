import type { NotionColor } from "#core/integrations";
import type { Day } from "#core/time";
import { isLedBy, leadsOf, NO_LEAD } from "./notionImport";
import { isPast } from "./notionPages";
import type { NotionDatabaseSetup, NotionOption } from "./notionTypes";
import type { Chantier } from "./types";

/** Some of the chantiers, as listed together. */
export type ChantierSection = {
  /** Unique, unlike the title: statuses are named by the user. */
  key: string;
  title: string;
  items: Chantier[];
  /** Of the status in Notion that they have. */
  color?: NotionColor;
  /** Whether it's closed at first. */
  isClosed?: boolean;
  /** Whether it's shown even without items. */
  isKept?: boolean;
};

/** The key of the section of those that the synced sprints added. */
export const ADDED = "added";

/** What they are listed under. */
export const FROM_SPRINTS = "From the sprints";

const isActive = ({ completedAt }: Chantier): boolean => !completedAt;
const isCompleted = ({ completedAt }: Chantier): boolean => !!completedAt;
const isAdded = ({ fromSprint }: Chantier): boolean => fromSprint;
const isOfUser = ({ fromSprint }: Chantier): boolean => !fromSprint;
const isListed = ({ isDismissed }: Chantier): boolean => !isDismissed;

/** Those that the user dismissed. */
export const dismissedChantiers = (
  chantiers: readonly Chantier[],
): Chantier[] => chantiers.filter(({ isDismissed }) => isDismissed);

/**
 * The sections of the list, maybe empty: those of the user, then the ones that the synced sprints added, the completed
 * ones last. Without the dismissed ones.
 */
export const chantierSections = (
  chantiers: readonly Chantier[],
  setup: Pick<NotionDatabaseSetup, "lastCheck"> | null,
): ChantierSection[] => {
  const listed = chantiers.filter(isListed);
  const added = listed.filter(isAdded);
  return [
    ...userSections(listed.filter(isOfUser), setup),
    {
      key: ADDED,
      title: FROM_SPRINTS,
      items: [...added.filter(isActive), ...added.filter(isCompleted)],
      isClosed: true,
      // The dismissed ones can be brought back from there
      isKept: listed.length < chantiers.length,
    },
  ];
};

/**
 * By status in Notion if the workspace has a database there (`setup`), those only in todai after them. Just by state
 * otherwise.
 */
const userSections = (
  chantiers: readonly Chantier[],
  setup: Pick<NotionDatabaseSetup, "lastCheck"> | null,
): ChantierSection[] => {
  const active = chantiers.filter(isActive);
  const completed = chantiers.filter(isCompleted);
  if (!setup)
    return [
      { key: "active", title: "In progress", items: active },
      { key: "completed", title: "Completed", items: completed },
    ];

  const statusOf = ({ notion }: Chantier) => notion?.page?.status ?? null;
  // Then those that Notion doesn't list (anymore, or not yet)
  const statuses = new Map<string, NotionOption>();
  for (const status of [
    ...(setup.lastCheck?.statuses ?? []),
    ...active.map(statusOf),
  ]) {
    if (status && !statuses.has(status.id)) statuses.set(status.id, status);
  }
  return [
    ...[...statuses.values()].map(({ id, name, color }) => ({
      key: `status:${id}`,
      title: name,
      color,
      items: active.filter((chantier) => statusOf(chantier)?.id === id),
    })),
    {
      key: "none",
      title: "No status",
      items: active.filter((it) => it.notion && !statusOf(it)),
    },
    {
      key: "unlinked",
      title: "Only in todai",
      items: active.filter(({ notion }) => !notion),
    },
    { key: "finished", title: "Finished", items: completed, isClosed: true },
  ];
};

const pageOf = ({ notion }: Chantier) => notion?.page ?? null;

/**
 * Whose chantiers can be shown among `chantiers`: each one leads some, the user first. `null` is for all of them. Empty
 * if nobody leads any.
 */
export const leadOptions = (
  chantiers: readonly Chantier[],
  userId: string | undefined,
): { leadId: string | null; label: string }[] => {
  const pages = chantiers.flatMap((it) => pageOf(it) ?? []);
  if (pages.every(({ leads }) => leads.length === 0)) return [];
  const has = (leadId: string) => pages.some((page) => isLedBy(page, leadId));
  return [
    { leadId: null, label: "Anyone" },
    ...(userId && has(userId) ? [{ leadId: userId, label: "Me" }] : []),
    ...(has(NO_LEAD) ? [{ leadId: NO_LEAD, label: "Nobody" }] : []),
    ...leadsOf(pages, userId).map(({ id, name }) => ({
      leadId: id,
      label: name,
    })),
  ];
};

/** Those that `leadId` leads, or nobody if it's `NO_LEAD`: all of them if `null`. */
export const ledBy = (
  chantiers: readonly Chantier[],
  leadId: string | null,
): Chantier[] =>
  chantiers.filter((chantier) => {
    const page = pageOf(chantier);
    // Unknown until its page is read
    return leadId === null || (!!page && isLedBy(page, leadId));
  });

/** Whether `chantier` should be complete by now, as Notion tells. */
export const isLate = (chantier: Chantier, today: Day): boolean =>
  !chantier.completedAt && isPast(chantier.notion?.page?.dueDay, today);

/**
 * Those a ticket can be part of: not the completed or dismissed ones, unless it's already `selected`. The ones that the synced sprints
 * added are last.
 */
export const chantierOptions = (
  chantiers: readonly Chantier[],
  selected: Chantier["id"] | null,
): Chantier[] => {
  const options = chantiers.filter(
    (chantier) =>
      chantier.id === selected || (isActive(chantier) && isListed(chantier)),
  );
  return [...options.filter(isOfUser), ...options.filter(isAdded)];
};
