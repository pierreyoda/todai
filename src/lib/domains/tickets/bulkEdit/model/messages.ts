import type { IntegrationProblem } from "#core/integrations";
import { formatTime } from "#shared/utils/timestamps.ts";
import { countTickets } from "../../sync/model/messages";
import type { ChangePlan, Choice } from "./changes";
import type { ChangeOutcome } from "./types";

/** What the changes do to the tickets in todai: `null` if they complete or reopen none. */
export const describeCompletion = ({
  completes,
  reopens,
}: Pick<ChangePlan, "completes" | "reopens">): string | null => {
  if (completes > 0)
    return `This also completes ${countTickets(completes)} in todai`;
  if (reopens > 0) return `This also reopens ${countTickets(reopens)} in todai`;
  return null;
};

const describeProblem = (problem: IntegrationProblem): string => {
  switch (problem.kind) {
    case "offline":
      return "Notion could not be reached";
    case "token_refused":
      return "Notion refused your token: paste a new one in Settings › Integrations";
    case "token_missing":
      return "Your Notion token is missing: paste it again in Settings › Integrations";
    case "rate_limited":
      return `Notion asks to wait until ${formatTime(problem.resetAt)}`;
    case "failed":
      return problem.message;
    case "signed_out":
    case "gh_missing":
      return "Notion could not be asked";
  }
};

/** How many tickets may leave todai, and why: `null` if none does. */
export const describeLeaves = ({
  leaves,
  sprint,
}: Pick<ChangePlan, "leaves" | "sprint">): string | null => {
  if (leaves === 0 || !sprint) return null;
  const tickets = `${countTickets(leaves)} can leave todai`;
  if (!sprint.to) return `${tickets}: only their sprint keeps them there`;
  return sprint.to.syncTickets
    ? `${tickets}: ${sprint.to.name} may not sync the tickets of their team`
    : `${tickets}: the tickets of ${sprint.to.name} aren't synced`;
};

const describeMissing = ({ option, sprint }: Choice): string => {
  if (option && sprint)
    return "This status or this sprint isn't in Notion anymore";
  return sprint
    ? "This sprint, or the column of the sprints, isn't in Notion anymore"
    : "This status isn't in Notion anymore";
};

/** Why a ticket wasn't changed as `choice`: `null` if it was. */
export const describeOutcome = (
  outcome: ChangeOutcome,
  choice: Choice,
): string | null => {
  switch (outcome.kind) {
    case "updated":
    case "unchanged":
      return null;
    case "changed":
      return outcome.current
        ? `Changed in Notion meanwhile, to ${outcome.current.name}: left as is`
        : "Emptied in Notion meanwhile: left as is";
    case "moved":
      return outcome.sprints.length > 0
        ? `Moved in Notion meanwhile, to ${outcome.sprints.join(" + ")}: left as is`
        : "Taken out of its sprint in Notion meanwhile: left as is";
    case "too_many_sprints":
      return "It's in more than 25 sprints, which Notion doesn't tell all: left as is";
    case "gone":
      return "Its page can't be read in Notion anymore";
    case "not_allowed":
      return "Your Notion token can't update this page";
    case "missing":
      return describeMissing(choice);
    case "problem":
      return outcome.isUnsure
        ? "Notion didn't answer: it may be changed. Try again to know"
        : describeProblem(outcome.problem);
  }
};
