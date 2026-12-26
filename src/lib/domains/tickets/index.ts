/** What the rest of the frontend may use of domains/tickets. */
export { createAddTicketMutation } from "./api/mutations";
export {
  monthTicketsQueryOptions,
  ticketKeys,
  ticketMonthsQueryOptions,
  ticketsByIdsQueryOptions,
  ticketsQueryOptions,
} from "./api/queries";
export { default as TicketBoard } from "./board/ui/TicketBoard.svelte";
export { openLink } from "./links/api/openLink";
export { linkKeys, linkStatusKeys } from "./links/api/queries";
export { describeProblem } from "./links/model/statuses";
export { default as NotionDoneRules } from "./links/ui/NotionDoneRules.svelte";
export { createWeighing } from "./model/people";
export type { DayTicket, Ticket, TicketScope } from "./model/types";
export { onTicketOpened } from "./state/openedTickets";
export { createPointedTicket } from "./state/pointedTicket.svelte";
export { createScopeTickets } from "./state/scopeTickets.svelte";
export {
  createTicketPeople,
  type TicketPeople,
} from "./state/ticketPeople.svelte";
export {
  revealTicket,
  type TicketPlace,
  tellHidden,
  ticketToShow,
} from "./state/ticketToShow.svelte";
export { createRefreshTicketsMutation } from "./sync/api/mutations";
export {
  ticketStatusesQueryOptions,
  ticketSyncQueryOptions,
} from "./sync/api/queries";
export { describeObstacle } from "./sync/model/messages";
export { heldOf, notionIdOf } from "./sync/model/synced";
export type { SyncScope, TicketStatus } from "./sync/model/types";
export { createTicketSync } from "./sync/state/ticketSync.svelte";
export { default as NextSprintSync } from "./sync/ui/NextSprintSync.svelte";
export { default as SyncedTicketsSettings } from "./sync/ui/SyncedTicketsSettings.svelte";
export { default as TicketSyncStartModal } from "./sync/ui/TicketSyncStartModal.svelte";
export { default as TicketSyncSwitch } from "./sync/ui/TicketSyncSwitch.svelte";
export { default as MatchingTicketsOffer } from "./ui/MatchingTicketsOffer.svelte";
export { default as SprintEndOffer } from "./ui/SprintEndOffer.svelte";
export { default as SprintOffers } from "./ui/SprintOffers.svelte";
export { default as TicketPanel } from "./ui/TicketPanel.svelte";
export { default as TicketSummaryItem } from "./ui/TicketSummaryItem.svelte";
export { default as TicketWindow } from "./ui/TicketWindow.svelte";
