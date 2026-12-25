import { createQuery } from "@tanstack/svelte-query";
import { teamQueryOptions } from "#domains/team";
import { teamPeopleQueryOptions } from "../api/queries";
import type { TeamPerson } from "../model/types";

/** Who a GitHub username is among the people of the team. Must be called during component initialization. */
export const createPersonOf = () => {
  const team = createQuery(() => teamQueryOptions);
  const login = $derived(team.data?.login ?? null);
  const picked = createQuery(() => ({
    ...teamPeopleQueryOptions(login),
    enabled: !!team.data,
  }));
  return (assignee: string): Pick<TeamPerson, "id" | "isMe"> | undefined =>
    assignee === login
      ? { id: assignee, isMe: true }
      : picked.data?.people.find(({ githubLogin }) => githubLogin === assignee);
};
