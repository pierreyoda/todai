import type { UUID } from "node:crypto";
import type { TicketStatus } from "../sync/model/types";
import type { Ticket } from "./types";

export const ticket = (
  title: string,
  changes: Partial<Ticket> = {},
): Ticket => ({
  id: title as UUID,
  day: null,
  sprintId: null,
  chantierId: null,
  assignee: null,
  title,
  description: null,
  estimate: null,
  completedAt: null,
  deletedAt: null,
  startedAt: null,
  completed: false,
  position: "a",
  createdAt: new Date(0),
  updatedAt: new Date(0),
  urgent: false,
  tagIds: [],
  links: [],
  ...changes,
});

/** A ticket synced with a page whose status is `status`, if it has one. */
export const synced = (
  title: string,
  status?: string,
  changes: Partial<Ticket> = {},
): Ticket =>
  ticket(title, {
    ...changes,
    notion: {
      pageId: title,
      decides: { progress: true, estimate: false },
      isPlaced: false,
    },
    links: [
      {
        id: title as UUID,
        ticketId: title as UUID,
        createdAt: new Date(0),
        kind: "notion",
        url: `https://www.notion.so/${title}`,
        label: title,
        notion: { id: title },
        snapshot: {
          type: "notion_page",
          title,
          status: status ? { name: status, color: "blue" } : undefined,
          assignees: [],
          tags: [],
          lastEditedAt: new Date(0),
          inTrash: false,
        },
      },
    ],
  });

export const status = (
  name: string,
  values: Partial<TicketStatus> = {},
): TicketStatus => ({
  id: `id of ${name}`,
  name,
  color: "blue",
  isHidden: false,
  isFinished: false,
  isAlmostDone: false,
  isCancelled: false,
  dateColumnId: null,
  isDateColumnMissing: false,
  ...values,
});
