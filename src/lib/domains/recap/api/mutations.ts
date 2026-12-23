import { createMutation, useQueryClient } from "@tanstack/svelte-query";
import { movePerson, withMember } from "../model/people";
import type { RecapPeople, RecapPerson } from "../model/types";
import { invokeRecap } from "./commands";
import { recapKeys } from "./queries";

/** What the user changes of the people of Team Recap. */
export type RecapChange =
  | { kind: "add"; id: string; name: string; isMe: boolean }
  | { kind: "remove"; id: string }
  /** Just before the person `before`, or to the end if `null`. */
  | { kind: "move"; id: string; before: string | null }
  | { kind: "member"; id: string; login: string | null };

const invokeChange = (change: RecapChange) => {
  const { id } = change;
  switch (change.kind) {
    case "add":
      return invokeRecap({ name: "add_recap_person", args: { id } });
    case "remove":
      return invokeRecap({ name: "remove_recap_person", args: { id } });
    case "move":
      return invokeRecap({
        name: "move_recap_person",
        args: { id, before: change.before },
      });
    case "member":
      return invokeRecap({
        name: "set_recap_member",
        args: { id, login: change.login },
      });
  }
};

/** What `people` is to become. */
const applyChange = (
  people: readonly RecapPerson[],
  change: RecapChange,
): RecapPerson[] => {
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
 * Changes the people of Team Recap, one change after the other: shown right away, then put back if that fails. Must be
 * called during component initialization.
 */
export const createChangeRecapMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    scope: { id: "recapPeople" },
    mutationFn: invokeChange,
    onMutate: async (change) => {
      const queryKey = recapKeys.allPeople();
      await queryClient.cancelQueries({ queryKey });
      queryClient.setQueriesData<RecapPeople>(
        { queryKey },
        (recap) =>
          recap && {
            people: applyChange(recap.people, change),
            missingMembers: recap.missingMembers.filter(
              ({ personId }) => change.kind !== "add" || personId !== change.id,
            ),
          },
      );
    },
    // As stored, even on failure
    onSettled: () => queryClient.invalidateQueries({ queryKey: recapKeys.all }),
  }));
};
