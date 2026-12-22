import { expect, it } from "vitest";
import { describeNotionProblem } from "./notionProblems";

it("tells what helps for each problem", () => {
  expect(describeNotionProblem({ kind: "offline" }).fix).toBe("retry");
  for (const kind of ["token_refused", "token_missing"] as const)
    expect(describeNotionProblem({ kind }).fix).toBe("integrations");
  expect(
    describeNotionProblem({
      kind: "rate_limited",
      resetAt: new Date(2026, 11, 22, 14, 5),
    }).text,
  ).toBe("Notion asked to wait until 14:05");
  // In the middle of a sentence
  expect(
    describeNotionProblem({ kind: "failed", message: "It broke." }).text,
  ).toBe("It broke");
});
