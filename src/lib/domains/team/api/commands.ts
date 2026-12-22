import type { Workspace } from "#domains/workspaces";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type {
  Member,
  SharedScope,
  Team,
  TeamCreation,
  TeamLocation,
  TeamRepository,
} from "../model/types";

/** All about the active workspace, with the GitHub account it's connected to. */
type TeamCommands = {
  /** `null` if it's local. */
  get_team: { returns: Team | null };
  /** By username, as of the last pull: none if it's local. */
  list_team_members: { returns: Member[] };
  get_shared_scope: { returns: SharedScope };
  /**
   * `repository` is its URL, or `owner/name`; `branch` is its default one if left out. Fails if it's public, empty, or
   * can't be read.
   */
  check_team_repository: {
    args: { repository: string; branch?: string };
    returns: TeamRepository;
  };
  /** Publishes the team with only the user in it: their tickets are only shared by their first push. */
  create_team: {
    args: { name: string; location: TeamLocation; merge: boolean };
    returns: TeamCreation;
  };
  /** Creates a workspace with the team in it, and switches to it. Creates nothing if it fails. */
  join_team: {
    args: { name: string; path: string; location: TeamLocation };
    returns: Workspace;
  };
  /** Fails if it's the folder of another team. Returns the URL of the pull request left open, if any. */
  move_team: { args: { location: TeamLocation }; returns: string | null };
  /** Returns the URL of the pull request left open under the former account, if any. */
  confirm_team_account: { returns: string | null };
  /** Keeps all the data of the workspace. Returns the URL of the pull request left open, if any. */
  leave_team: { returns: string | null };
};

export const invokeTeam = createInvoker<TeamCommands>("team command");
