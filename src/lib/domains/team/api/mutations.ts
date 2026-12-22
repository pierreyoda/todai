import {
  createMutation,
  type QueryClient,
  useQueryClient,
} from "@tanstack/svelte-query";
import {
  canSwitchWorkspace,
  invalidateActiveWorkspace,
  runAfterWorkspaceSwitch,
} from "#domains/workspaces";
import type { MutationHooks } from "#shared/ipc/mutations.ts";
import type {
  PullOutcome,
  PushOutcome,
  Side,
  TeamConflict,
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

/**
 * Saves what's being edited, as before switching to another workspace: its data then changes as much as with another
 * database.
 */
const saveDrafts = async () => {
  if (!(await canSwitchWorkspace()))
    throw new Error("What you were writing in this workspace isn't saved yet.");
};

/** Refreshes everything that comes from the active workspace's database, as after a switch. */
const refreshWorkspace = (queryClient: QueryClient) =>
  Promise.all([
    runAfterWorkspaceSwitch(),
    invalidateActiveWorkspace(queryClient),
  ]);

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
      await saveDrafts();
      return invokeTeam({ name: "join_team", args });
    },
    onSuccess: (_, joining) => {
      hooks.onSuccess?.(undefined, joining);
      // Returned so the mutation stays pending until everything is refetched from its database.
      return refreshWorkspace(queryClient);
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

/** Merges the team's changes into the active workspace. Must be called during component initialization. */
export const createPullMutation = (
  hooks: MutationHooks<void, PullOutcome> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async () => {
      await saveDrafts();
      return invokeTeam({ name: "pull_team" });
    },
    // Unlike the others, hooks last: the window that keeps the user from editing what's outdated closes with them
    onSuccess: async (outcome) => {
      await refreshWorkspace(queryClient);
      hooks.onSuccess?.(outcome);
    },
  }));
};

/** Pulls, then publishes the changes of the active workspace. Must be called during component initialization. */
export const createPushMutation = (
  hooks: MutationHooks<
    { merge: boolean; reviewers: readonly string[] },
    PushOutcome
  > = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async (args: {
      merge: boolean;
      reviewers: readonly string[];
    }) => {
      await saveDrafts();
      return invokeTeam({ name: "push_team", args });
    },
    onSuccess: async (outcome, args) => {
      await refreshWorkspace(queryClient);
      hooks.onSuccess?.(outcome, args);
    },
    // It may have pulled before it failed.
    onError: () => refreshWorkspace(queryClient),
  }));
};

/** Resolves a conflict, keeping the value of a side. Must be called during component initialization. */
export const createResolveConflictMutation = () => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async ({
      conflict: { path, field },
      side,
    }: {
      conflict: TeamConflict;
      side: Side;
    }) => {
      // Else, a description saved later would replace what was picked
      await saveDrafts();
      return invokeTeam({
        name: "resolve_team_conflict",
        args: { path, field, side },
      });
    },
    // Even on failure: it may be about a conflict that isn't one anymore. As after a switch, for the editor of a note
    // to show the text that was picked.
    onSettled: () => refreshWorkspace(queryClient),
  }));
};

/** Gives up the changes of a pull request closed without being merged. Must be called during initialization. */
export const createDiscardChangesMutation = (
  hooks: MutationHooks<void> = {},
) => {
  const queryClient = useQueryClient();
  return createMutation(() => ({
    mutationFn: async () => {
      await saveDrafts();
      return invokeTeam({ name: "discard_team_changes" });
    },
    onSuccess: async () => {
      await refreshWorkspace(queryClient);
      hooks.onSuccess?.();
    },
  }));
};
