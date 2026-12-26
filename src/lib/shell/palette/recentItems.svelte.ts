/** What was opened last, to go back to it: its name comes from the workspace. */
export type RecentItem = {
  kind: "ticket" | "sprint" | "chantier" | "note";
  /** A day for a note. */
  id: string;
};

/** More than those shown: some may be deleted since. */
const MAX_KEPT = 20;
const KINDS: readonly unknown[] = ["ticket", "sprint", "chantier", "note"];

const storageKey = (workspaceId: string) => `todai:recent:${workspaceId}`;

const isRecentItem = (value: unknown): value is RecentItem =>
  typeof value === "object" &&
  value !== null &&
  "kind" in value &&
  KINDS.includes(value.kind) &&
  "id" in value &&
  typeof value.id === "string";

export const isSameItem = (a: RecentItem, b: RecentItem | undefined): boolean =>
  a.kind === b?.kind && a.id === b.id;

const read = (workspaceId: string): RecentItem[] => {
  try {
    const stored: unknown = JSON.parse(
      localStorage.getItem(storageKey(workspaceId)) ?? "[]",
    );
    return Array.isArray(stored) ? stored.filter(isRecentItem) : [];
  } catch {
    return [];
  }
};

/** What the user opened last in each workspace, on this machine only. */
export class RecentItems {
  readonly #byWorkspace = $state<Record<string, RecentItem[]>>({});

  /** The last one first. */
  in(workspaceId: string): readonly RecentItem[] {
    return this.#byWorkspace[workspaceId] ?? read(workspaceId);
  }

  add(workspaceId: string, item: RecentItem) {
    const others = this.in(workspaceId).filter((it) => !isSameItem(it, item));
    const items = [item, ...others].slice(0, MAX_KEPT);
    this.#byWorkspace[workspaceId] = items;
    try {
      localStorage.setItem(storageKey(workspaceId), JSON.stringify(items));
    } catch {
      // Only until todai is restarted, then
    }
  }
}

export const recentItems = new RecentItems();
