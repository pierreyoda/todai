import type { IntegrationProblem } from "#core/integrations";
import { formatTime } from "#shared/utils/timestamps.ts";

/** Why the chantiers, or the sprints, aren't up to date with Notion, and what the user can do. */
export type NotionProblem = {
  text: string;
  /** What helps: trying again, or changing the connection in the settings. */
  fix: "retry" | "integrations";
};

export const describeNotionProblem = (
  problem: IntegrationProblem,
): NotionProblem => {
  switch (problem.kind) {
    case "offline":
      return { text: "Notion could not be reached", fix: "retry" };
    case "token_refused":
      return {
        text: "Notion refused this workspace's token",
        fix: "integrations",
      };
    case "token_missing":
      return {
        text: "This workspace's Notion token isn't in your Keychain anymore",
        fix: "integrations",
      };
    case "rate_limited":
      return {
        text: `Notion asked to wait until ${formatTime(problem.resetAt)}`,
        fix: "retry",
      };
    case "failed":
      return { text: problem.message.replace(/\.$/, ""), fix: "retry" };
    // Only GitHub's
    case "gh_missing":
    case "signed_out":
      return { text: "Notion could not be asked", fix: "retry" };
  }
};
