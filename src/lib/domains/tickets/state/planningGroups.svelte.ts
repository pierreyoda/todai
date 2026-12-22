import { createQuery } from "@tanstack/svelte-query";
import { type Day, dateToTodaiDate, formatWeek } from "#core/time";
import {
  type Chantier,
  chantierOptions,
  chantiersQueryOptions,
  type Sprint,
  sprintOptions,
  sprintsQueryOptions,
} from "#domains/planning";
import type { PlanningGroupKind, Ticket, TicketScope } from "../model/types";
import { isSprintLocked } from "../sync/model/synced";

/** What a ticket can be planned in, besides a day: a sprint, or a chantier. */
export type PlanningGroup = Pick<Sprint, "id" | "name"> & {
  /** A chantier's. */
  color?: string;
  /** E.g. a sprint's days. */
  detail?: string;
  /** A sprint's. */
  endDay?: Day;
  /** Whether a synced sprint added it, for a chantier. */
  isAdded?: boolean;
};

const ofSprint = ({ id, name, startDay, endDay }: Sprint): PlanningGroup => ({
  id,
  name,
  detail: formatWeek({ start: startDay, end: endDay }),
  endDay,
});
const ofChantier = ({
  id,
  name,
  color,
  fromSprint,
}: Chantier): PlanningGroup => ({ id, name, color, isAdded: fromSprint });

/** The workspace's sprints, or its chantiers. Must be called during component initialization. */
export const createPlanningGroups = (kind: PlanningGroupKind) => {
  const sprints = createQuery(() => ({
    ...sprintsQueryOptions,
    enabled: kind === "sprint",
  }));
  const chantiers = createQuery(() => ({
    ...chantiersQueryOptions,
    enabled: kind === "chantier",
  }));
  const all = $derived(
    kind === "sprint"
      ? (sprints.data ?? []).map(ofSprint)
      : (chantiers.data ?? []).map(ofChantier),
  );

  return {
    /** The one having this ID: none for a deleted one, which tickets may still refer to. */
    find: (id: PlanningGroup["id"] | null) =>
      all.find((group) => group.id === id),
    /** Those to choose from: `selected`, and the ones that aren't over. The added chantiers are last. */
    optionsFor: (selected: PlanningGroup["id"] | null): PlanningGroup[] =>
      kind === "sprint"
        ? sprintOptions(
            sprints.data ?? [],
            selected,
            dateToTodaiDate(new Date()),
          ).map(ofSprint)
        : chantierOptions(chantiers.data ?? [], selected).map(ofChantier),
  };
};

/**
 * What a ticket is planned on besides what its view, `getScope()`, is about. Must be called during component
 * initialization.
 */
export const createTicketPlanning = (
  getTicket: () => Ticket,
  getScope: () => TicketScope,
) => {
  const sprints = createPlanningGroups("sprint");
  const chantiers = createPlanningGroups("chantier");
  const planning = $derived.by(() => {
    const { day, sprintId, chantierId } = getTicket();
    const { kind } = getScope();
    return {
      day: kind === "day" ? null : day,
      sprint: kind === "sprint" ? undefined : sprints.find(sprintId),
      chantier: kind === "chantier" ? undefined : chantiers.find(chantierId),
      isSprintLocked: isSprintLocked(
        getTicket(),
        sprints.find(sprintId)?.endDay,
        dateToTodaiDate(new Date()),
      ),
    };
  });
  return {
    get current() {
      return planning;
    },
    get any() {
      return !!(planning.day || planning.sprint || planning.chantier);
    },
  };
};
