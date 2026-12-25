import type { UUID } from "node:crypto";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type { PeopleTickets, TeamPeople, TicketPerson } from "../model/types";

/** All about the active workspace. The names are those of Team Recap, which had the only page about these people. */
type PeopleCommands = {
  get_recap_people: { returns: TeamPeople };
  /** The people of the synced tickets, and those picked: first those with the most tickets in the sprint. */
  list_ticket_people: {
    args: { sprintId: UUID | null };
    returns: TicketPerson[];
  };
  /** Those of the chantiers, and those of the sprint. */
  list_people_tickets: {
    args: { sprintId: UUID | null };
    returns: PeopleTickets[];
  };
  /** At the end. */
  add_recap_person: { args: { id: string }; returns: null };
  remove_recap_person: { args: { id: string }; returns: null };
  /** Just before the person `before`, or to the end if `null`. */
  move_recap_person: {
    args: { id: string; before: string | null };
    returns: null;
  };
  /** Nobody else is the team member `login` then. */
  set_recap_member: {
    args: { id: string; login: string | null };
    returns: null;
  };
};

export const invokePeople = createInvoker<PeopleCommands>("people command");
