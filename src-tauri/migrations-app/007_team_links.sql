-- The workspaces shared with a team: the others are local. Their synchronization data is in their own database.
CREATE TABLE
  team_links (
    -- UUIDv7, unique to this workspace on this computer. A new one is made when the link moves to another location.
    id TEXT PRIMARY KEY,
    -- At most one team per workspace, whose link goes with it.
    workspace_id TEXT NOT NULL UNIQUE REFERENCES workspaces (id) ON DELETE CASCADE,
    -- Where the team folder is, as JSON: its content depends on the kind of storage.
    location TEXT NOT NULL,
    -- The user, as the team knows them: their GitHub username in lowercase, their ID on GitHub, and their name if they
    -- have one. The synchronization stops while the workspace is connected to another account.
    login TEXT NOT NULL CHECK (login <> ''),
    github_id INTEGER NOT NULL,
    member_name TEXT,
    -- What `team.json` tells, or will tell once it's published.
    team_id TEXT NOT NULL,
    team_name TEXT NOT NULL,
    team_created_at INTEGER NOT NULL
  );
