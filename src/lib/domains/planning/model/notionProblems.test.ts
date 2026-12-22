import { expect, it } from "vitest";
import { describeChantiersProblem } from "./notionProblems";

it("tells what helps for each problem", () => {
  expect(describeChantiersProblem({ kind: "offline" }).fix).toBe("retry");
  for (const kind of ["token_refused", "token_missing"] as const)
    expect(describeChantiersProblem({ kind }).fix).toBe("integrations");
  expect(
    describeChantiersProblem({
      kind: "rate_limited",
      resetAt: new Date(2026, 11, 22, 14, 5),
    }).text,
  ).toBe("Notion asked to wait until 14:05");
  // In the middle of a sentence
  expect(
    describeChantiersProblem({ kind: "failed", message: "It broke." }).text,
  ).toBe("It broke");
});
