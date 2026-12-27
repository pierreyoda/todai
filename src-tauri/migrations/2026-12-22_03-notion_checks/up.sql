-- What the checks of the Notion database of the chantiers keep, besides what they tell of each page.
--
-- What Notion last told of the database, as JSON: the setup that it was read with, its statuses in their order, and the
-- names of its columns. NULL until its pages are read.
ALTER TABLE notion_database_state
ADD COLUMN last_read TEXT;

-- The database that a page was read from. The pages without a chantier are those to suggest.
ALTER TABLE chantier_pages
ADD COLUMN data_source_id TEXT;
