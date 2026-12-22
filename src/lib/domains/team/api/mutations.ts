import { createMutation, useQueryClient } from "@tanstack/svelte-query";
import {
  canSwitchWorkspace,
  invalidateActiveWorkspace,
  runAfterWorkspaceSwitch,
} from "#domains/workspaces";
import type { MutationHooks } from "#shared/ipc/mutations.ts";
import type {
  TeamCreation,
  TeamLocation,
  TeamRepository,
} from "../model/types";
import { invokeTeam } from "./commands";
import { teamKeys } from "./queries";

type NewTeam = { name: string; location: TeamLocation; merge: boolean };
type Joining = { name: string; path: string; location: TeamLocation };
/** The URL of the pull request left open, if any. */
type LeftOpen = string | null;

/** Checks that a repository can have a team folder. Must be called during component initialization. */
export const createCheckRepositoryMutation = (
  hooks: MutationHooks<unknown, TeamRepository> = {},
) =>
  createMutation(() => ({
    mutationFn: (args: { repository: string; branch?: string }) =>
      invokeTeam({ name: "check_team_repository", args }),
    onSuccess: (repository, args) => hooks.onSuccess?.(repository, args),
  }));

/** Shares the active workspace with a new team. Must be called during component initialization. */
export const createCreateTeamMutation = (
  hooks: MutationHooks<NewTeam, TeamCreation> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (args: NewTeam) => invokeTeam({ name: "create_team", args }),
    onSuccess: (creation, team) => hooks.onSuccess?.(creation, team),
    // Even on failure: it may have been published before it
    onSettled: () => queryClient.invalidateQueries({ queryKey: teamKeys.all }),
  }));
};

/**
 * Joins a team in a new workspace, then switches to it: once what's being edited in the current one is saved, as any
 * other switch. Must be called during component initialization.
 */
export const createJoinTeamMutation = (hooks: MutationHooks<Joining> = {}) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async (args: Joining) => {
      if (!(await canSwitchWorkspace()))
        throw new Error(
          "What you were writing in this workspace isn't saved yet.",
        );
      return invokeTeam({ name: "join_team", args });
    },
    onSuccess: (_, joining) => {
      hooks.onSuccess?.(undefined, joining);
      // Returned so the mutation stays pending until everything is refetched from its database.
      return Promise.all([
        runAfterWorkspaceSwitch(),
        invalidateActiveWorkspace(queryClient),
      ]);
    },
  }));
};

/** Follows the team to a copy of its folder. Must be called during component initialization. */
export const createMoveTeamMutation = (
  hooks: MutationHooks<TeamLocation, LeftOpen> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: (location: TeamLocation) =>
      invokeTeam({ name: "move_team", args: { location } }),
    onSuccess: (leftOpen, location) => {
      hooks.onSuccess?.(leftOpen, location);
      return queryClient.invalidateQueries({ queryKey: teamKeys.all });
    },
  }));
};

/**
 * Lets the team know the user by the account the workspace is now connected to. Must be called during component
 * initialization.
 */
export const createConfirmAccountMutation = (
  hooks: MutationHooks<void, LeftOpen> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => invokeTeam({ name: "confirm_team_account" }),
    onSuccess: (leftOpen) => {
      hooks.onSuccess?.(leftOpen);
      return queryClient.invalidateQueries({ queryKey: teamKeys.all });
    },
  }));
};

/** Makes the active workspace local again. Must be called during component initialization. */
export const createLeaveTeamMutation = (
  hooks: MutationHooks<void, LeftOpen> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: () => invokeTeam({ name: "leave_team" }),
    onSuccess: (leftOpen) => {
      hooks.onSuccess?.(leftOpen);
      return queryClient.invalidateQueries({ queryKey: teamKeys.all });
    },
  }));
};
