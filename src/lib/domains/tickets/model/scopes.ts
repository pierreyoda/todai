import type { Planning, Ticket, TicketScope } from "./types";

/** Where a ticket created from the view of `scope` is planned, so that it shows there. */
export const planningOf = (scope: TicketScope): Planning => {
  switch (scope.kind) {
    case "day":
      return { day: scope.day };
    case "sprint":
      return { sprintId: scope.id };
    case "chantier":
      return { chantierId: scope.id };
    case "backlog":
      return {};
  }
};

/** A view showing `ticket`, the narrowest first. A completed ticket planned on nothing is in none: the backlog then. */
export const scopeOf = ({
  day,
  sprintId,
  chantierId,
}: Pick<Ticket, "day" | "sprintId" | "chantierId">): TicketScope => {
  if (day) return { kind: "day", day };
  if (sprintId) return { kind: "sprint", id: sprintId };
  if (chantierId) return { kind: "chantier", id: chantierId };
  return { kind: "backlog" };
};
