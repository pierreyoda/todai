import { createQuery } from "@tanstack/svelte-query";
import { teamMembersQueryOptions, teamQueryOptions } from "../api/queries";
import { memberName, sortedMembers } from "../model/members";

/** The members of the active workspace's team, the user first: none if it's local. Must be called during init. */
export const createTeamMembers = () => {
  const team = createQuery(() => teamQueryOptions);
  const members = createQuery(() => teamMembersQueryOptions);
  const sorted = $derived(sortedMembers(members.data ?? [], team.data?.login));
  return {
    get all() {
      return sorted;
    },
    /** Whether `login` is the user. */
    isMe: (login: string) => login === team.data?.login,
    /** How `login` is called: also someone who left the team, by their username. */
    nameOf: (login: string) =>
      memberName(
        sorted.find((member) => member.login === login) ?? {
          login,
          name: null,
        },
      ),
  };
};
