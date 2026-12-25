import type { Day } from "#core/time";
import { type Sprint, sprintsByState } from "#domains/planning";
import type { NotionOption } from "../../links/model/types";
import type { Ticket } from "../../model/types";
import { pageLinkOf, peopleOf } from "../../sync/model/synced";
import type { BulkEdit, SprintPreview, TicketEdit } from "./types";

/** How many tickets can be changed at once. */
export const MAX_CHANGES = 100;

export type SprintName = Pick<Sprint, "id" | "name">;

/** What to set the tickets to: an option, a sprint (`null` for none), or both. */
export type Choice = {
  option?: { column: BulkEdit["column"]; to: NotionOption };
  sprint?: { to: Sprint | null; isSingle: boolean };
};

/** A ticket to change. */
export type TicketChange = {
  ticket: Ticket;
  /** Only if it's another one: what it has, `null` for none. */
  option: { from: NotionOption | null } | null;
  /** Only if they're others. */
  sprints: { from: SprintName[]; to: SprintName[] } | null;
  edit: TicketEdit;
};

/** What a choice does to some tickets, for the user to confirm. */
export type ChangePlan = Choice & {
  changes: TicketChange[];
  /** They're already as asked. */
  same: Ticket[];
  /** What they have isn't known yet: left as is. */
  unknown: Ticket[];
  /** How many tickets it completes in todai, and how many it reopens. */
  completes: number;
  reopens: number;
  /** How many of them may leave todai. */
  leaves: number;
  /** Whether some of them stay in sprints that ended. */
  keepsEnded: boolean;
};

/** What a synced ticket has in the column `columnId`, as Notion last told: `undefined` if it didn't. */
export const optionOf = (
  ticket: Pick<Ticket, "notion" | "links">,
  columnId: string,
): NotionOption | null | undefined => {
  const snapshot = pageLinkOf(ticket)?.snapshot;
  if (snapshot?.type !== "notion_page") return undefined;
  const value = snapshot.columns?.find(
    ({ propertyId }) => propertyId === columnId,
  )?.value;
  return value?.kind === "status" || value?.kind === "select"
    ? (value.option ?? null)
    : undefined;
};

/** What decides whether the tickets are complete. */
export type Completion = {
  statusColumn: { id: string };
  finishedOptions: readonly { id: string }[];
};

const optionChange = (
  ticket: Ticket,
  { column, to }: NonNullable<Choice["option"]>,
) => {
  const from = optionOf(ticket, column.id);
  if (from === undefined) return undefined;
  const edit: TicketEdit["option"] = {
    columnId: column.id,
    expected: from?.id ?? null,
    optionId: to.id,
  };
  return { shown: from?.id === to.id ? null : { from }, edit };
};

const sprintChange = (
  preview: SprintPreview | undefined,
  { to, isSingle }: NonNullable<Choice["sprint"]>,
  sprints: readonly Sprint[],
) => {
  if (!preview) return undefined;
  const { ended, open } = preview;
  const edit: TicketEdit["sprint"] = {
    expected: open,
    sprintId: to?.id ?? null,
    isSingle,
  };
  const isSame = to ? open.length === 1 && open[0] === to.id : !open.length;
  if (isSame) return { shown: null, edit };
  const named = (ids: readonly Sprint["id"][]): SprintName[] =>
    sprints.filter(({ id }) => ids.includes(id));
  const kept = isSingle && to ? [] : named(ended);
  return {
    shown: {
      from: [...named(ended), ...named(open)],
      to: to ? [...kept, to] : kept,
    },
    edit,
  };
};

/** `previews` are for the sprint of `choice`, if it has one, and `sprints` all those of the workspace. */
export const planChanges = (
  tickets: readonly Ticket[],
  choice: Choice,
  completion: Completion | null | undefined,
  previews: readonly SprintPreview[] = [],
  sprints: readonly Sprint[] = [],
): ChangePlan => {
  const plan: ChangePlan = {
    ...choice,
    changes: [],
    same: [],
    unknown: [],
    completes: 0,
    reopens: 0,
    leaves: 0,
    keepsEnded: false,
  };
  const previewOf = new Map(previews.map((it) => [it.ticketId, it]));
  const isCompletion =
    !!choice.option && completion?.statusColumn.id === choice.option.column.id;
  const isFinished = !!completion?.finishedOptions.some(
    ({ id }) => id === choice.option?.to.id,
  );
  for (const ticket of tickets) {
    const preview = previewOf.get(ticket.id);
    const option = choice.option && optionChange(ticket, choice.option);
    const sprint =
      choice.sprint && sprintChange(preview, choice.sprint, sprints);
    if ((choice.option && !option) || (choice.sprint && !sprint)) {
      plan.unknown.push(ticket);
      continue;
    }
    if (!option?.shown && !sprint?.shown) {
      plan.same.push(ticket);
      continue;
    }
    plan.changes.push({
      ticket,
      option: option?.shown ?? null,
      sprints: sprint?.shown ?? null,
      edit: {
        ticketId: ticket.id,
        option: option?.edit ?? null,
        sprint: sprint?.edit ?? null,
      },
    });
    if (option?.shown && isCompletion) {
      if (isFinished && !ticket.completed) plan.completes++;
      if (!isFinished && ticket.completed) plan.reopens++;
    }
    if (sprint?.shown && preview) {
      if (preview.canLeave) plan.leaves++;
      const isKept = !(choice.sprint?.isSingle && choice.sprint.to);
      if (preview.ended.length > 0 && isKept) plan.keepsEnded = true;
    }
  }
  return plan;
};

/**
 * The names of `sprints`, without repeating what they start with, e.g. "Sprint 41 + 42": only their numbers if that's all
 * that tells apart those of the workspace, `all`. `null` for none.
 */
export const nameSprints = (
  sprints: readonly SprintName[],
  all: readonly SprintName[],
): string | null => {
  if (sprints.length === 0) return null;
  const parts = ({ name }: SprintName) => {
    const [, start, number] = name.match(/^(.*?)(\d+)$/) ?? [];
    return { name, start, number };
  };
  const starts = new Set(all.map((sprint) => parts(sprint).start));
  let last = starts.size === 1 ? [...starts][0] : undefined;
  return sprints
    .map(parts)
    .map(({ name, start, number }) => {
      const isRepeated = start !== undefined && start === last;
      last = start;
      return isRepeated ? number : name;
    })
    .join(" + ");
};

/** A sprint that tickets can be put in, for the bar. */
export type SprintChoice = {
  sprint: Sprint;
  /** Which one it is, for the current ones and those just before and after. */
  mark?: "previous" | "current" | "next";
};

/** The sprints that come from Notion, but those that ended before the previous one: the soonest first, as `sprints`. */
export const sprintChoices = (
  sprints: readonly Sprint[],
  today: Day,
): SprintChoice[] => {
  const inNotion = sprints.filter(({ notion }) => notion?.isAvailable);
  const { ended, current, upcoming } = sprintsByState(inNotion, today);
  const [previous] = ended;
  const [next, ...later] = upcoming;
  return [
    ...(previous ? [{ sprint: previous, mark: "previous" } as const] : []),
    ...current.map((sprint) => ({ sprint, mark: "current" }) as const),
    ...(next ? [{ sprint: next, mark: "next" } as const] : []),
    ...later.map((sprint) => ({ sprint })),
  ];
};

/** Its unique ID in Notion, e.g. TOD-31, if it has one. */
export const uniqueIdOf = (
  ticket: Pick<Ticket, "notion" | "links">,
): string | undefined => {
  const link = pageLinkOf(ticket);
  return link?.snapshot?.type === "notion_page" && link.snapshot.uniqueId
    ? link.label
    : undefined;
};

/** The people that a ticket has in Notion, but the user, whose name there is `me`: `null` without any. */
export const describePeople = (
  ticket: Pick<Ticket, "notion" | "links">,
  me: string | undefined,
): string | null => {
  const people = peopleOf(ticket);
  const others = people.filter((name) => name !== me);
  if (others.length === 0) return null;
  const names = others.join(", ");
  return others.length < people.length ? `You, ${names}` : names;
};

/** Whether choices named `names` can be shown next to each other in `room`, in pixels, after `label`: else, in a menu. */
export const fitInRow = (
  names: readonly string[],
  label: string,
  room: number,
): boolean => {
  // The width of a character, on average, then what's around a name
  const text = [...names, label].join("").length * 7.5;
  return text + names.length * 44 <= room;
};
