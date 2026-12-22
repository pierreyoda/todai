/** Where a team folder is, by kind of storage. */
export type TeamLocation = {
  kind: "github";
  owner: string;
  name: string;
  /** The team branch. */
  branch: string;
  /** Its path in the repository, empty for its root. */
  folder: string;
};

/** The team that the active workspace is shared with. */
export type Team = {
  name: string;
  location: TeamLocation;
  /**
   * The GitHub username that the team knows the user by, in lowercase: the synchronization stops while the workspace is
   * connected to another account.
   */
  login: string;
  /** The pull request that creates the team, while it's not merged as far as todai knows: nobody can join yet. */
  creationUrl: string | null;
};

export type Member = {
  /** Their GitHub username, in lowercase. */
  login: string;
  githubId: number;
  name: string | null;
};

/** What the first push of the active workspace would share. */
export type SharedScope = {
  tickets: number;
  sprints: number;
  chantiers: number;
  tags: number;
};

/** A repository that can have a team folder. */
export type TeamRepository = {
  owner: string;
  name: string;
  branch: string;
  /** Whether all the members of the company that owns it can read it. */
  isInternal: boolean;
  /** Whether the user can push to it, which they need to be in a team. */
  canWrite: boolean;
  /** Its team folders on this branch. */
  teams: { folder: string; name: string }[];
  /** Whether it has too many files to find all its team folders. */
  hasMore: boolean;
};

/** What became of the pull request that creates a team. */
export type TeamCreation = {
  /** Set if it's still to be merged. */
  url: string | null;
  /** Why it wasn't merged, if that's what was asked. */
  refusal: string | null;
};
