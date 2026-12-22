import type { NotionColor } from "#core/integrations";
import type { Day } from "#core/time";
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
};

/**
 * The sections of the list, maybe empty: by status in Notion if the workspace has a database there (`setup`), those only
 * in todai after them. Just by state otherwise.
 */
export const chantierSections = (
  chantiers: readonly Chantier[],
  setup: Pick<NotionDatabaseSetup, "lastCheck"> | null,
): ChantierSection[] => {
  const active = chantiers.filter(({ completedAt }) => !completedAt);
  const completed = chantiers.filter(({ completedAt }) => !!completedAt);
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

/** Whether `chantier` should be complete by now, as Notion tells. */
export const isLate = (chantier: Chantier, today: Day): boolean =>
  !chantier.completedAt && isPast(chantier.notion?.page?.dueDay, today);

/** Those a ticket can be part of: not the completed ones, unless it's already `selected`. */
export const chantierOptions = (
  chantiers: readonly Chantier[],
  selected: Chantier["id"] | null,
): Chantier[] =>
  chantiers.filter(({ id, completedAt }) => id === selected || !completedAt);
