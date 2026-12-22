import { createTeamMembers } from "#domains/team";
import { type AssigneeFilter, validFilter } from "../model/assignees";

/** The assignee whose tickets are the only ones shown, in a list or a board. Must be called during initialization. */
export const createTicketAssigneeFilter = () => {
  const members = createTeamMembers();
  let picked = $state<AssigneeFilter | null>(null);
  // Not the one of another workspace, just left
  const applied = $derived(validFilter(picked, members.all));
  return {
    members,
    get applied() {
      return applied;
    },
    pick: (filter: AssigneeFilter | null) => {
      picked = filter;
    },
  };
};

export type TicketAssigneeFilter = ReturnType<
  typeof createTicketAssigneeFilter
>;
