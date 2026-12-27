-- The GitHub pull requests of the synced tickets, by the page that Notion has for each: only known on this computer, as
-- each ticket shares the links it gets from them.
CREATE TABLE
  notion_pull_requests (
    page_id TEXT PRIMARY KEY CHECK (length(page_id) = 32),
    -- Its address on GitHub, normalized, which never changes. NULL when Notion doesn't give it: asked again with each
    -- full check.
    url TEXT,
    -- When the page was created: a part of the ID of the link. NULL when Notion doesn't give it.
    created_at INTEGER,
    CHECK ((url IS NULL) = (created_at IS NULL))
  );
