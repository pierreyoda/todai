import type { invokeAgenda } from "../../../src/lib/domains/agenda/api/commands";
import type { invokeCharts } from "../../../src/lib/domains/charts/api/commands";
import type { invokeIntegrations } from "../../../src/lib/domains/integrations/api/commands";
import type { invokeNotes } from "../../../src/lib/domains/notes/api/commands";
import type { invokePeople } from "../../../src/lib/domains/people/api/commands";
import type { invokePlanning } from "../../../src/lib/domains/planning/api/commands";
import type { invokeRecap } from "../../../src/lib/domains/recap/api/commands";
import type { invokeTags } from "../../../src/lib/domains/tags/api/commands";
import type { invokeTeam } from "../../../src/lib/domains/team/api/commands";
import type { invokeTickets } from "../../../src/lib/domains/tickets/api/commands";
import type { invokeBulkEdit } from "../../../src/lib/domains/tickets/bulkEdit/api/commands";
import type {
  invokeLinks,
  invokeNotionRules,
} from "../../../src/lib/domains/tickets/links/api/commands";
import type { invokeTicketSync } from "../../../src/lib/domains/tickets/sync/api/commands";
import type { invokeWorkspaces } from "../../../src/lib/domains/workspaces/api/commands";
import type { invokeBackups } from "../../../src/lib/domains/workspaces/backups/api/commands";

/*
 * What the simulated backend has to answer, from the types of the application: `pnpm check` tells when a command is
 * missing, or answers something else.
 */

type Invoke = (invocation: never) => Promise<unknown>;
type NameOf<F extends Invoke> = Parameters<F>[0] extends infer Invocation
  ? Invocation extends { name: infer Name extends string }
    ? Name
    : never
  : never;
type ArgsOf<F extends Invoke> = Parameters<F>[0] extends { args?: infer Args }
  ? NonNullable<Args>
  : never;
/** Those that return nothing are typed as `never` in the application. */
type Returned<F extends Invoke> = [Awaited<ReturnType<F>>] extends [never]
  ? null
  : Awaited<ReturnType<F>>;
type Handler<F extends Invoke> = (
  args: ArgsOf<F>,
) => Returned<F> | Promise<Returned<F>>;

/** Answers all the commands: a failure is a text that's thrown, as from Rust. */
export type Handlers = {
  [N in NameOf<typeof invokeAgenda>]: Handler<typeof invokeAgenda<N>>;
} & {
  [N in NameOf<typeof invokeBackups>]: Handler<typeof invokeBackups<N>>;
} & {
  [N in NameOf<typeof invokeBulkEdit>]: Handler<typeof invokeBulkEdit<N>>;
} & {
  [N in NameOf<typeof invokeCharts>]: Handler<typeof invokeCharts<N>>;
} & {
  [N in NameOf<typeof invokeIntegrations>]: Handler<
    typeof invokeIntegrations<N>
  >;
} & {
  [N in NameOf<typeof invokeLinks>]: Handler<typeof invokeLinks<N>>;
} & {
  [N in NameOf<typeof invokeNotes>]: Handler<typeof invokeNotes<N>>;
} & {
  [N in NameOf<typeof invokeNotionRules>]: Handler<typeof invokeNotionRules<N>>;
} & {
  [N in NameOf<typeof invokePeople>]: Handler<typeof invokePeople<N>>;
} & {
  [N in NameOf<typeof invokePlanning>]: Handler<typeof invokePlanning<N>>;
} & {
  [N in NameOf<typeof invokeRecap>]: Handler<typeof invokeRecap<N>>;
} & {
  [N in NameOf<typeof invokeTags>]: Handler<typeof invokeTags<N>>;
} & {
  [N in NameOf<typeof invokeTeam>]: Handler<typeof invokeTeam<N>>;
} & {
  [N in NameOf<typeof invokeTicketSync>]: Handler<typeof invokeTicketSync<N>>;
} & {
  [N in NameOf<typeof invokeTickets>]: Handler<typeof invokeTickets<N>>;
} & {
  [N in NameOf<typeof invokeWorkspaces>]: Handler<typeof invokeWorkspaces<N>>;
};

export type CommandName = keyof Handlers;
