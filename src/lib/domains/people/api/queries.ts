import type { UUID } from "node:crypto";
import { keepPreviousData, queryOptions } from "@tanstack/svelte-query";
import { ticketsKey } from "#shared/ipc/queryClient.ts";
import { spreadHues } from "../model/colors";
import type { TeamPeople } from "../model/types";
import { invokePeople } from "./commands";

/** With the tickets, as they tell who's there: a check of them can also give someone a new name. */
export const peopleKeys = {
  all: [...ticketsKey, "people"] as const,
  /** Those that the user picked. */
  allTeam: () => [...peopleKeys.all, "team"] as const,
  team: (login: string | null) => [...peopleKeys.allTeam(), login] as const,
  ofTickets: (sprintId: UUID | null) =>
    [...peopleKeys.all, "ofTickets", sprintId] as const,
  tickets: (sprintId: UUID | null) =>
    [...peopleKeys.all, "tickets", sprintId] as const,
};

/** Kept out of the function below: only done again when the people change. */
const withHues = (team: TeamPeople): TeamPeople => {
  const hues = spreadHues(team.people.map(({ id }) => id));
  return {
    ...team,
    people: team.people.map((person) => ({
      ...person,
      hue: hues.get(person.id),
    })),
  };
};

/** The people that the user picked. `login` is who the user is in their team, if there's one: who's who depends on it. */
export const teamPeopleQueryOptions = (login: string | null) =>
  queryOptions({
    queryKey: peopleKeys.team(login),
    queryFn: () => invokePeople({ name: "get_recap_people" }),
    select: withHues,
  });

/** Those that can be picked, with their number of tickets in the sprint `sprintId`. */
export const ticketPeopleQueryOptions = (sprintId: UUID | null) =>
  queryOptions({
    queryKey: peopleKeys.ofTickets(sprintId),
    queryFn: () =>
      invokePeople({ name: "list_ticket_people", args: { sprintId } }),
    // While the sprints load
    placeholderData: keepPreviousData,
  });

/** The tickets of the chantiers and those of the sprint `sprintId`, with who has them: the same ones together. */
export const peopleTicketsQueryOptions = (sprintId: UUID | null) =>
  queryOptions({
    queryKey: peopleKeys.tickets(sprintId),
    queryFn: () =>
      invokePeople({ name: "list_people_tickets", args: { sprintId } }),
    // While another sprint loads
    placeholderData: keepPreviousData,
  });
