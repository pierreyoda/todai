-- When the user removed the link of a chantier to a page: a synced sprint doesn't add this page again. NULL for a page
-- that was only seen.
ALTER TABLE notion_seen_pages
ADD COLUMN unlinked_at INTEGER;
