-- Where the synchronization of the workspace stands, for its current link, as for `sync_files`.
CREATE TABLE
  sync_state (
    link_id TEXT PRIMARY KEY,
    -- When it was last pulled.
    pulled_at INTEGER,
    -- The user's last proposal, whose content is in `sync_files`: 'open', or 'closed' if it was closed without being
    -- accepted. NULL if there's none, or once it's accepted.
    proposal_state TEXT CHECK (proposal_state IN ('open', 'closed')),
    -- Where to see it.
    proposal_url TEXT,
    -- Whether the team changed one of its files since: pushing again updates it.
    proposal_outdated INTEGER NOT NULL DEFAULT 0 CHECK (proposal_outdated IN (0, 1)),
    CHECK ((proposal_state IS NULL) = (proposal_url IS NULL))
  );
