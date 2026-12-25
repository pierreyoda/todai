import { createMutation, useQueryClient } from "@tanstack/svelte-query";
import { movePerson, withMember } from "../model/selection";
import type { TeamPeople, TeamPerson } from "../model/types";
import { invokePeople } from "./commands";
import { peopleKeys } from "./queries";

/** What the user changes of the people of the team. */
export type PeopleChange =
  | { kind: "add"; id: string; name: string; isMe: boolean }
  | { kind: "remove"; id: string }
  /** Just before the person `before`, or to the end if `null`. */
  | { kind: "move"; id: string; before: string | null }
  | { kind: "member"; id: string; login: string | null };

const invokeChange = (change: PeopleChange) => {
  const { id } = change;
  switch (change.kind) {
    case "add":
      return invokePeople({ name: "add_recap_person", args: { id } });
    case "remove":
      return invokePeople({ name: "remove_recap_person", args: { id } });
    case "move":
      return invokePeople({
        name: "move_recap_person",
        args: { id, before: change.before },
      });
    case "member":
      return invokePeople({
        name: "set_recap_member",
        args: { id, login: change.login },
      });
  }
};

/** What `people` is to become. */
const applyChange = (
  people: readonly TeamPerson[],
  change: PeopleChange,
): TeamPerson[] => {
  switch (change.kind) {
    case "add": {
      const { id, name, isMe } = change;
      return [...people, { id, name, isMe, githubLogin: null }];
    }
    case "remove":
      return people.filter(({ id }) => id !== change.id);
    case "move":
      return movePerson(people, change.id, change.before);
    case "member":
      return withMember(people, change.id, change.login);
  }
};

/**
 * Changes the people of the team, one change after the other: shown right away, then put back if that fails. Must be
 * called during component initialization.
 */
export const createChangePeopleMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    scope: { id: "teamPeople" },
    mutationFn: invokeChange,
    onMutate: async (change) => {
      const queryKey = peopleKeys.allTeam();
      await queryClient.cancelQueries({ queryKey });
      queryClient.setQueriesData<TeamPeople>(
        { queryKey },
        (team) =>
          team && {
            people: applyChange(team.people, change),
            suggestions: team.suggestions.filter(
              ({ personId, login }) =>
                change.kind !== "member" ||
                (change.id !== personId && change.login !== login),
            ),
            missingMembers: team.missingMembers.filter(
              ({ personId }) => change.kind !== "add" || personId !== change.id,
            ),
          },
      );
    },
    // As stored, even on failure
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: peopleKeys.all }),
  }));
};
