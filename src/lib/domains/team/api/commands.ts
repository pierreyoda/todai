import type { Workspace } from "#domains/workspaces";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type {
  Member,
  PreviewedChange,
  PullOutcome,
  PushOutcome,
  SharedScope,
  Side,
  SyncStatus,
  Team,
  TeamConflict,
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
  /** `null` if it's local. As todai knows, without asking GitHub. */
  get_sync_status: { returns: SyncStatus | null };
  /** Backs the workspace up first if this changes it. */
  pull_team: { returns: PullOutcome };
  /** By path. Without asking GitHub. */
  preview_push: { returns: PreviewedChange[] };
  /** Pulls first. Merged at once if `merge`, with what was in review: else, `reviewers` (usernames) are asked. */
  push_team: {
    args: { merge: boolean; reviewers: readonly string[] };
    returns: PushOutcome;
  };
  list_team_conflicts: { returns: TeamConflict[] };
  resolve_team_conflict: {
    args: { path: string; field: string; side: Side };
    returns: null;
  };
  /** Only those of a pull request closed without being merged. Backs the workspace up first. */
  discard_team_changes: { returns: null };
};

export const invokeTeam = createInvoker<TeamCommands>("team command");
