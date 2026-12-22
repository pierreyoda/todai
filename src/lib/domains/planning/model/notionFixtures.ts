import type { ChantierPage, NotionOption } from "./notionTypes";

/** For tests only: an option of a column of Notion, whose ID is its name. */
export const notionOption = (name: string): NotionOption => ({
  id: name,
  name,
  color: "default",
});

/** For tests only: the page `pageId`, with nothing but a title unless `set`. */
export const chantierPage = (
  pageId: string,
  set: Partial<ChantierPage> = {},
): ChantierPage => ({
  pageId,
  title: `Page ${pageId}`,
  status: null,
  types: [],
  leads: [],
  dueDay: null,
  ticketCount: null,
  createdAt: new Date(0),
  lastEditedAt: new Date(0),
  ...set,
});
