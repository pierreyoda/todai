DROP VIEW ticket_sprint_pages;
DROP TABLE sprint_refusals;
DROP TABLE gone_sprint_pages;
DROP TABLE notion_sprint_state;
ALTER TABLE notion_database DROP COLUMN sprints;
DROP INDEX idx_sprints_notion_page;
ALTER TABLE sprints DROP COLUMN notion_page_id;
