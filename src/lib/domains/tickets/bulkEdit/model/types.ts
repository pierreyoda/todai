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

/** The change of a ticket: the options by their ID. */
export type OptionChange = {
  ticketId: UUID;
  columnId: string;
  /** The one that the user saw, `null` for none: the ticket is left as is if it has another one in Notion. */
  expected: string | null;
  optionId: string;
};

/**
 * What became of the change of a ticket:
 * - `updated`;
 * - `unchanged`: it already had this option in Notion;
 * - `changed`: it isn't as the user saw it anymore, but has the option `current`. Left as is;
 * - `gone`: its page can't be read, or isn't a ticket anymore;
 * - `not_allowed`: the token can't change its page;
 * - `missing`: the database doesn't have the column or the option anymore;
 * - `problem`: Notion couldn't be asked. The ticket may be changed if `isUnsure`: trying again tells it.
 */
export type OptionOutcome =
  | { kind: "updated" }
  | { kind: "unchanged" }
  | { kind: "changed"; current: NotionOption | null }
  | { kind: "gone" }
  | { kind: "not_allowed" }
  | { kind: "missing" }
  | { kind: "problem"; problem: IntegrationProblem; isUnsure: boolean };
