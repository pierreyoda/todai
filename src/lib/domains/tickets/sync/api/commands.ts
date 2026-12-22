import type { UUID } from "node:crypto";
import type { Channel } from "@tauri-apps/api/core";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type {
  ChantierTicketSync,
  Departures,
  NotionTickets,
  ReadyTickets,
  StatusArrangement,
  TicketSetupChoices,
  TicketStatuses,
  TicketsRefresh,
} from "../model/types";

type TicketSyncCommands = {
  /**
   * The databases that can be the one of the tickets, with the columns of `dataSourceId`, or else of the current or best
   * one. Fails if Notion can't be asked.
   */
  get_ticket_setup_choices: {
    args: { dataSourceId: string | null };
    returns: TicketSetupChoices;
  };
  /** Another database than the current one stops the synchronization of all the chantiers. */
  set_ticket_setup: { args: { setup: NotionTickets }; returns: null };
  /** Reads all of them in Notion, telling how many as it goes. Fails if one of them couldn't be read. */
  read_chantier_tickets: {
    args: { chantierId: UUID; setup: NotionTickets; onRead: Channel<number> };
    returns: ReadyTickets;
  };
  /** With what was last read: all the tickets are written, or none. The tickets `ticketIds` become those of their page. */
  start_ticket_sync: {
    args: { chantierId: UUID; ticketIds: readonly string[] };
    returns: null;
  };
  /** What `stop_ticket_sync` would do. */
  count_ticket_sync_stop: { args: { chantierId: UUID }; returns: Departures };
  /** Deletes the tickets that nobody used: the others stay in the chantier. */
  stop_ticket_sync: { args: { chantierId: UUID }; returns: Departures };
  /** Those that the user deleted. Returns how many. */
  restore_synced_tickets: { args: { chantierId: UUID }; returns: number };
  /** Doesn't ask Notion. */
  get_ticket_sync: { args: { chantierId: UUID }; returns: ChantierTicketSync };
  /** Asks Notion, if it's long enough ago or if `force`: then for all the tickets. Does nothing if they aren't synced. */
  refresh_chantier_tickets: {
    args: { chantierId: UUID; force: boolean };
    returns: TicketsRefresh;
  };
  /** Doesn't ask Notion. */
  get_ticket_statuses: { returns: TicketStatuses };
  /** For all the chantiers, on this computer only: `null` to follow Notion. */
  arrange_ticket_statuses: {
    args: { arrangement: StatusArrangement | null };
    returns: null;
  };
};

export const invokeTicketSync = createInvoker<TicketSyncCommands>("command");
