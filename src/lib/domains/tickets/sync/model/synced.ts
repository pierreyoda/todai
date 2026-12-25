import type { Day } from "#core/time";
import type { Held } from "#domains/people";
import type { TicketLink } from "../../links/model/types";
import type { Ticket } from "../../model/types";

/** Why a synced ticket can't be completed or reopened in todai. */
export const STATUS_FROM_NOTION = "Its status comes from Notion";

/** Why the sprint of a ticket can't be changed in todai: see `isSprintLocked`. */
export const SPRINT_FROM_NOTION = "Its sprint comes from Notion";

/** Whether the sprint of `ticket` can't be changed: it comes from Notion, and ends on `endDay`, today or later. */
export const isSprintLocked = (
  { notion }: Pick<Ticket, "notion">,
  endDay: Day | undefined,
  today: Day,
): boolean => !!notion?.isPlaced && endDay !== undefined && endDay >= today;

/** The link of a synced ticket to its page in Notion. */
export const pageLinkOf = ({
  notion,
  links,
}: Pick<Ticket, "notion" | "links">): TicketLink | undefined =>
  notion ? links.find((link) => link.notion?.id === notion.pageId) : undefined;

/** The name of the status of a synced ticket in Notion, if it has one. */
export const statusNameOf = (
  ticket: Pick<Ticket, "notion" | "links">,
): string | undefined => {
  const snapshot = pageLinkOf(ticket)?.snapshot;
  return snapshot?.type === "notion_page" ? snapshot.status?.name : undefined;
};

/** The names of the people of a synced ticket in Notion, as far as Notion told: the first few. */
export const peopleOf = (
  ticket: Pick<Ticket, "notion" | "links">,
): readonly string[] => {
  const snapshot = pageLinkOf(ticket)?.snapshot;
  return snapshot?.type === "notion_page" ? snapshot.assignees : [];
};

/** What tells who has `ticket`, in Notion and in todai. */
export const heldOf = (
  ticket: Pick<Ticket, "notion" | "links" | "assignee">,
): Held => {
  const snapshot = pageLinkOf(ticket)?.snapshot;
  return {
    assignee: ticket.assignee,
    isSynced: !!ticket.notion,
    people:
      (snapshot?.type === "notion_page" && snapshot.synced?.personIds) || null,
  };
};

/** The unique ID of a ticket in Notion, e.g. TOD-31: of its synced page, else of the first page that it has a link to. */
export const notionIdOf = (
  ticket: Pick<Ticket, "notion" | "links">,
): string | undefined =>
  [pageLinkOf(ticket), ...ticket.links].find(
    (link) => link?.snapshot?.type === "notion_page" && link.snapshot.uniqueId,
  )?.label;
