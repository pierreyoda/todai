import type { NotionSchemaColumn } from "../../links/model/types";
import type { BulkEdit } from "./types";

/** Those that a bulk edit can change: with one option at a time. */
export const editableColumns = (
  columns: readonly NotionSchemaColumn[],
): NotionSchemaColumn[] =>
  columns.filter(({ kind }) => kind === "status" || kind === "select");

/** What of the settings isn't in Notion anymore: `null` if it's all there. */
export const lostFrom = (
  { column, options }: BulkEdit,
  columns: readonly NotionSchemaColumn[],
): string | null => {
  const found = columns.find(({ propertyId }) => propertyId === column.id);
  if (!found)
    return `“${column.name}” isn't in Notion anymore: choose another column.`;
  const lost = options.filter(
    ({ id }) => !found.options.some((option) => option.id === id),
  );
  if (lost.length === 0) return null;
  const names = lost.map(({ name }) => `“${name}”`).join(", ");
  return `${names} ${lost.length === 1 ? "isn't" : "aren't"} in Notion anymore, and can't be picked.`;
};
