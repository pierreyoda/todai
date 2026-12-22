import { createQuery } from "@tanstack/svelte-query";
import { myTicketsQueryOptions } from "../api/queries";
import { isMine, PEOPLE, type People } from "../model/people";
import type { Ticket, TicketScope } from "../model/types";

const STORAGE_KEY = "todai:sprint-people";

const readPeople = (): People => {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    return PEOPLE.find((people) => people === stored) ?? "everyone";
  } catch {
    return "everyone";
  }
};

/** The same for all the sprints, as a list or as a board: kept on this machine. */
let picked = $state(readPeople());

const pickPeople = (people: People) => {
  picked = people;
  try {
    localStorage.setItem(STORAGE_KEY, people);
  } catch {
    // Only until todai is restarted, then
  }
};

/**
 * Whether only the tickets of the user are shown, among the `getTickets()` of a sprint: only once some come from Notion,
 * where they can be other people's. Must be called during component initialization.
 */
export const createTicketPeople = (
  getScope: () => TicketScope,
  getTickets: () => readonly Ticket[],
) => {
  const sprintId = $derived.by(() => {
    const scope = getScope();
    return scope.kind === "sprint" ? scope.id : undefined;
  });
  const isAvailable = $derived(
    !!sprintId && getTickets().some(({ notion }) => !!notion),
  );
  const isMineOnly = $derived(isAvailable && picked === "mine");
  const query = createQuery(() => ({
    // Only asked for a sprint
    ...myTicketsQueryOptions(sprintId as NonNullable<typeof sprintId>),
    enabled: isMineOnly,
  }));
  const myIds = $derived(new Set<string>(query.data));
  return {
    get isAvailable() {
      return isAvailable;
    },
    get current(): People {
      return isMineOnly ? "mine" : "everyone";
    },
    /** For all the sprints. */
    pick: pickPeople,
    get isMineOnly() {
      return isMineOnly;
    },
    /** Whether the ones of the user aren't known yet. */
    get isPending() {
      return isMineOnly && query.isPending;
    },
    get error() {
      return isMineOnly ? query.error : null;
    },
    isShown: (ticket: Ticket): boolean => !isMineOnly || isMine(ticket, myIds),
  };
};

export type TicketPeople = ReturnType<typeof createTicketPeople>;
