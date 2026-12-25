import type { UUID } from "node:crypto";
import type { IntegrationProblem } from "#core/integrations";
import type { NotionOption } from "../../links/model/types";

/** What a bulk edit of the synced tickets changes in Notion, as picked by the user for this workspace. */
export type BulkEdit = {
  /** A status or a select column of the tickets. */
  column: { id: string; name: string };
  /** Those that it can be set to, in Notion's order. None until the user picks them. */
  options: NotionOption[];
};

/** How the tickets are related to the sprints in Notion. */
export type SprintColumn = {
  /** Whether a ticket can only be in one sprint: a new one then replaces those that ended too. */
  isSingle: boolean;
};

/** The sprints of a ticket, as last told by Notion, and whether nothing may keep it in todai once in the new one. */
export type SprintPreview = {
  ticketId: UUID;
  /** It stays in them. The soonest first. */
  ended: UUID[];
  /** The new one replaces them: it's among them if the ticket is already in it, even if it ended. */
  open: UUID[];
  canLeave: boolean;
};

/** What to change on the page of a ticket, which is left as is if it isn't as the user saw it anymore. */
export type TicketEdit = {
  ticketId: UUID;
  /** The options by their ID, `expected` being the one that the user saw: `null` for none. */
  option: {
    columnId: string;
    expected: string | null;
    optionId: string;
  } | null;
  /** `expected` are the sprints that the user saw, without those it stays in. A `null` one is for none. */
  sprint: {
    expected: UUID[];
    sprintId: UUID | null;
    isSingle: boolean;
  } | null;
};

/**
 * What became of the change of a ticket:
 * - `updated`;
 * - `unchanged`: it was already as asked in Notion;
 * - `changed`: it isn't as the user saw it anymore, but has the option `current`. Left as is;
 * - `moved`: the same, but for the names of its sprints that didn't end;
 * - `too_many_sprints`: Notion doesn't tell them all, and changing them would lose some. Left as is;
 * - `gone`: its page can't be read, or isn't a ticket anymore;
 * - `not_allowed`: the token can't change its page;
 * - `missing`: the database doesn't have the column or the option anymore, or the sprint;
 * - `problem`: Notion couldn't be asked. The ticket may be changed if `isUnsure`: trying again tells it.
 */
export type ChangeOutcome =
  | { kind: "updated" }
  | { kind: "unchanged" }
  | { kind: "changed"; current: NotionOption | null }
  | { kind: "moved"; sprints: string[] }
  | { kind: "too_many_sprints" }
  | { kind: "gone" }
  | { kind: "not_allowed" }
  | { kind: "missing" }
  | { kind: "problem"; problem: IntegrationProblem; isUnsure: boolean };
