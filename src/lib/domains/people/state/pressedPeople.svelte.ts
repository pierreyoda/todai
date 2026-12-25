import type { GroupKey } from "../model/groups";
import { ME } from "../model/groups";

const STORAGE_KEY = "todai:pressed-people";
/** Where the filter "Mine" of the sprints was kept, before this one took its place. */
const OLD_STORAGE_KEY = "todai:sprint-people";

/** By the ID of their workspace. */
type Pressed = Record<string, GroupKey[]>;

const isPressed = (stored: unknown): stored is Pressed =>
  typeof stored === "object" &&
  stored !== null &&
  Object.values(stored).every(
    (keys) =>
      Array.isArray(keys) && keys.every((key) => typeof key === "string"),
  );

/** Whose tickets are the only ones shown in the sprints and the chantiers of each workspace: kept on this machine. */
export class PressedPeople {
  #pressed: Pressed = $state.raw({});
  /** For the workspaces where nobody was pressed since. */
  readonly #before: readonly GroupKey[] = [];

  constructor() {
    try {
      const stored = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}");
      if (isPressed(stored)) this.#pressed = stored;
      if (localStorage.getItem(OLD_STORAGE_KEY) === "mine") this.#before = [ME];
    } catch {
      // Nobody, then
    }
  }

  in(workspaceId: string): readonly GroupKey[] {
    return this.#pressed[workspaceId] ?? this.#before;
  }

  set(workspaceId: string, keys: readonly GroupKey[]) {
    this.#pressed = { ...this.#pressed, [workspaceId]: [...keys] };
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(this.#pressed));
    } catch {
      // Only until todai is restarted, then
    }
  }

  toggle(workspaceId: string, key: GroupKey) {
    const keys = this.in(workspaceId);
    this.set(
      workspaceId,
      keys.includes(key)
        ? keys.filter((other) => other !== key)
        : [...keys, key],
    );
  }
}

/** The same ones in all the sprints and the chantiers, as a list or as a board. */
export const pressedPeople = new PressedPeople();
