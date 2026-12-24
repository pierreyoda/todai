import type { IntegrationProblem } from "#core/integrations";
import { formatTime } from "#shared/utils/timestamps.ts";
import { countTickets } from "../../sync/model/messages";
import type { ChangePlan } from "./changes";
import type { OptionOutcome } from "./types";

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

/** Why a ticket wasn't changed: `null` if it has the option. */
export const describeOutcome = (outcome: OptionOutcome): string | null => {
  switch (outcome.kind) {
    case "updated":
    case "unchanged":
      return null;
    case "changed":
      return outcome.current
        ? `Changed in Notion meanwhile, to ${outcome.current.name}: left as is`
        : "Emptied in Notion meanwhile: left as is";
    case "gone":
      return "Its page can't be read in Notion anymore";
    case "not_allowed":
      return "Your Notion token can't update this page";
    case "missing":
      return "This status isn't in Notion anymore";
    case "problem":
      return outcome.isUnsure
        ? "Notion didn't answer: it may be changed. Try again to know"
        : describeProblem(outcome.problem);
  }
};
