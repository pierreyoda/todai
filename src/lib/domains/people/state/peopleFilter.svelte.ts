import { createQuery } from "@tanstack/svelte-query";
import { createTeamMembers, teamQueryOptions } from "#domains/team";
import { activeWorkspaceQueryOptions } from "#domains/workspaces";
import { teamPeopleQueryOptions } from "../api/queries";
import {
  type Counted,
  type GroupKey,
  groupsOf,
  keysOf,
  totalOf,
  validKeys,
  withUser,
} from "../model/groups";
import { createFindHolders } from "../model/holders";
import type { Held, TeamPerson } from "../model/types";
import { describeAbsence, nameList } from "../model/words";
import { pressedPeople } from "./pressedPeople.svelte";

/** Tickets of a page, with who has them: `weight` is that of each one, also for those that have none. */
export type HeldTickets = Held & Omit<Counted, "keys">;

/**
 * Whose tickets are shown, among the `getTickets()` of a page: everyone's until someone is pressed. Must be called during
 * component initialization.
 */
export const createPeopleFilter = (
  getTickets: () => readonly HeldTickets[],
) => {
  const workspace = createQuery(() => activeWorkspaceQueryOptions);
  const team = createQuery(() => teamQueryOptions);
  const members = createTeamMembers();
  const login = $derived(team.data?.login ?? null);
  const picked = createQuery(() => ({
    ...teamPeopleQueryOptions(login),
    enabled: team.data !== undefined,
  }));

  const people = $derived(
    withUser(picked.data?.people ?? [], {
      id: workspace.data?.notion?.userId,
      name:
        workspace.data?.notion?.name ??
        (login === null ? undefined : members.nameOf(login)),
      login,
    }),
  );
  const findHolders = $derived(createFindHolders(people, !!team.data));
  const keysFor = (held: Held) => keysOf(findHolders(held));

  const workspaceId = $derived(workspace.data?.id);
  // Until the people are known, not to show everyone's tickets in the meantime
  const kept = $derived.by(() => {
    if (!workspaceId) return [];
    const keys = pressedPeople.in(workspaceId);
    return picked.data ? validKeys(keys, people) : keys;
  });
  /**
   * Not if all the tickets are the user's, as there would be nothing to choose. Unless someone of the team is pressed: it's
   * then told that none is theirs, as in the list of the chantiers.
   */
  const isAvailable = $derived(
    getTickets().some(
      ({ isSynced, assignee }) => isSynced || assignee !== null,
    ) ||
      (getTickets().length > 0 &&
        kept.length > 0 &&
        !!picked.data?.people.length),
  );
  const pressed = $derived(new Set(isAvailable ? kept : []));
  const isIn = (keys: readonly GroupKey[]) =>
    keys.some((key) => pressed.has(key));

  const counted = $derived(
    getTickets().map((alike) => ({ ...alike, keys: keysFor(alike) })),
  );
  const groups = $derived(
    isAvailable && picked.data ? groupsOf(counted, people, pressed) : [],
  );
  const pressedGroups = $derived(groups.filter(({ key }) => pressed.has(key)));
  const total = $derived({
    names: nameList(pressedGroups.map(({ name }) => name)),
    ...totalOf(counted, isIn),
  });

  return {
    /** The ones to choose from: none if there's nothing to choose. */
    get groups() {
      return groups;
    },
    isPressed: (key: GroupKey) => pressed.has(key),
    isPersonPressed: (person: TeamPerson) => isIn(keysOf([person])),
    /** Whether someone is pressed: only their tickets are shown. */
    get isActive() {
      return pressed.size > 0;
    },
    /** Changes with those who are pressed. */
    get key() {
      return [...pressed].join();
    },
    /** Of all those who are pressed, together. */
    get total() {
      return total;
    },
    /** What to tell when none of the tickets is shown. */
    get absence() {
      return describeAbsence(pressedGroups);
    },
    /** Whether the user picked no one for their team yet. */
    get isTeamEmpty() {
      return picked.data?.people.length === 0;
    },
    /** Whether it's not known yet which tickets are shown. */
    get isPending() {
      return pressed.size > 0 && picked.isPending && !team.error;
    },
    get error() {
      return pressed.size > 0 ? (team.error ?? picked.error) : null;
    },
    isShown: (held: Held): boolean => pressed.size === 0 || isIn(keysFor(held)),
    /** Who of the team has some tickets: not the user, if they aren't one of the people they picked. */
    teammatesOf: (tickets: readonly Held[]) => {
      const keys = new Set(tickets.flatMap(keysFor));
      return (picked.data?.people ?? []).filter((person) =>
        keysOf([person]).some((key) => keys.has(key)),
      );
    },
    toggle: (key: GroupKey) => {
      if (!workspaceId) return;
      // Without those who were removed since
      pressedPeople.set(workspaceId, [...pressed]);
      pressedPeople.toggle(workspaceId, key);
    },
    clear: () => {
      if (workspaceId) pressedPeople.set(workspaceId, []);
    },
  };
};

export type PeopleFilter = ReturnType<typeof createPeopleFilter>;
