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

/** The user's last pull request, unless it's merged as far as todai knows. */
export type Proposal = {
  /** `closed` without being merged. */
  state: "open" | "closed";
  url: string;
  /** Whether the team changed one of its files since: pushing again updates it. */
  isOutdated: boolean;
};

/** A file of the team folder that's ignored, and never overwritten. */
export type IncorrectFile = { path: string; cause: string };

/** Where the synchronization of the active workspace stands. */
export type SyncStatus = {
  /** How many items a push would change. */
  toPush: number;
  /** How many items have changes that wait in the open pull request. */
  inReview: number;
  conflicts: number;
  incorrect: IncorrectFile[];
  proposal: Proposal | null;
  lastPulledAt: Date | null;
};

export type ItemKind =
  | "team"
  | "member"
  | "tag"
  | "sprint"
  | "chantier"
  | "ticket"
  /** The one that the chantiers of the team come from: its name is "None" once it's not used anymore. */
  | "Notion database"
  /** The people of Team Recap: it's named by what it's for. */
  | "selection"
  /** All those that an author shares in a month: their name is e.g. `octocat 2026-12`. */
  | "notes"
  /** One of them, in conflict with another computer of the user: its name is its day. */
  | "note";

/** A change that a push would publish, or that's already in the open pull request. */
export type PreviewedChange = {
  path: string;
  kind: ItemKind;
  /** The title or name of the item. */
  name: string;
  change:
    | { kind: "added" | "deleted" | "restored" }
    /** With what changed, e.g. "title". */
    | { kind: "edited"; fields: string[] };
  /** `undone` if it's in the open pull request, but not in the workspace anymore: a push removes it from there. */
  state: "toPush" | "inReview" | "undone";
};

/** A field that both the user and the team changed, to different values. */
export type TeamConflict = {
  path: string;
  kind: ItemKind;
  /** The title or name of the item. */
  name: string;
  /** As in the files. `deletedAt` when one side deleted the item, and the other one changed it. */
  field: string;
  base: unknown;
  local: unknown;
  team: unknown;
  /** The GitHub username of who last changed the item in the team's version, if known. */
  teamAuthor: string | null;
};

/** Whose value to keep. */
export type Side = "local" | "team";

export type PullOutcome = {
  /** How many items changed in the workspace. */
  changed: number;
  /** How many conflicts are to be resolved, older ones included. */
  conflicts: number;
};

export type PushOutcome =
  | { kind: "nothingToPush" }
  /** Nothing was published: they must be resolved first. */
  | { kind: "conflicts"; count: number }
  | { kind: "merged"; files: number }
  | {
      kind: "proposed";
      files: number;
      /** The pull request that they wait in. */
      url: string;
      /** Why they weren't merged, or nobody was asked to review them, if that's what was asked. */
      refusal: string | null;
    };
