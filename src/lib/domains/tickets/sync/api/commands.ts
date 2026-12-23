import type { UUID } from "node:crypto";
import type { Channel } from "@tauri-apps/api/core";
import { createInvoker } from "#shared/ipc/invoke.ts";
import type {
  NotionTickets,
  PickedTicket,
  ReadyTickets,
  SprintTeamChoices,
  SprintTeams,
  StatusArrangement,
  SyncScope,
  SyncStop,
  TicketSetupChoices,
  TicketStatuses,
  TicketSync,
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
  /** Another database than the current one stops the synchronization of all the chantiers and sprints. */
  set_ticket_setup: { args: { setup: NotionTickets }; returns: null };
  /**
   * Reads the teams that the tickets of the sprint `id` can have, by this `column` or else by the best one, then all of these
   * tickets, telling how many as it goes. Fails if one of them couldn't be read.
   */
  read_sprint_teams: {
    args: {
      id: UUID;
      setup: NotionTickets;
      column: string | null;
      onRead: Channel<number>;
    };
    returns: SprintTeamChoices;
  };
  /**
   * Reads all of them in Notion, telling how many as it goes, unless `read_sprint_teams` just did. Fails if one of them
   * couldn't be read. `teams` is for a sprint: `null` for all its tickets.
   */
  read_tickets_to_sync: {
    args: {
      scope: SyncScope;
      setup: NotionTickets;
      teams: SprintTeams | null;
      onRead: Channel<number>;
    };
    returns: ReadyTickets;
  };
  /** With what was last read: all the tickets are written, or none. The tickets `picked` become those of their page. */
  start_ticket_sync: {
    args: { scope: SyncScope; picked: readonly PickedTicket[] };
    returns: null;
  };
  /** What `stop_ticket_sync` would do. */
  count_ticket_sync_stop: { args: { scope: SyncScope }; returns: SyncStop };
  /** Deletes the tickets that nobody used: the others stay where they are. */
  stop_ticket_sync: { args: { scope: SyncScope }; returns: SyncStop };
  /** Those that the user deleted. Returns how many. */
  restore_synced_tickets: { args: { scope: SyncScope }; returns: number };
  /** Doesn't ask Notion. */
  get_ticket_sync: { args: { scope: SyncScope }; returns: TicketSync };
  /** Asks Notion, if it's long enough ago or if `force`: then for all the tickets. Does nothing if they aren't synced. */
  refresh_synced_tickets: {
    args: { scope: SyncScope; force: boolean };
    returns: TicketsRefresh;
  };
  /** Doesn't ask Notion. */
  get_ticket_statuses: { returns: TicketStatuses };
  /** For all the chantiers and sprints, on this computer only: `null` to follow Notion. */
  arrange_ticket_statuses: {
    args: { arrangement: StatusArrangement | null };
    returns: null;
  };
};

export const invokeTicketSync = createInvoker<TicketSyncCommands>("command");
