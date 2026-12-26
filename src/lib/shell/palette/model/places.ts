import { type Day, monthOf } from "#core/time";
import type { Chantier, Sprint } from "#domains/planning";
import type { Ticket, TicketPlace } from "#domains/tickets";

type Known = {
  today: Day;
  sprints: readonly Pick<Sprint, "id">[];
  chantiers: readonly Pick<Chantier, "id">[];
};

/** The page that shows `ticket` among others, if there's one. */
export const placeOf = (
  { sprintId, chantierId, day, completed }: Ticket,
  { today, sprints, chantiers }: Known,
): TicketPlace | undefined => {
  if (sprintId && sprints.some(({ id }) => id === sprintId))
    return { kind: "sprint", id: sprintId };
  if (chantierId && chantiers.some(({ id }) => id === chantierId))
    return { kind: "chantier", id: chantierId };
  if (day === today) return { kind: "day", day };
  // The calendar goes back from the current month
  if (day)
    return monthOf(day) <= monthOf(today)
      ? { kind: "calendar", day }
      : undefined;
  return completed ? undefined : { kind: "backlog" };
};

export const pathOf = (place: TicketPlace): string => {
  switch (place.kind) {
    case "sprint":
      return `/sprints/${place.id}`;
    case "chantier":
      return `/chantiers/${place.id}`;
    case "day":
      return "/";
    case "calendar":
      return "/calendar";
    case "backlog":
      return "/backlog";
  }
};
