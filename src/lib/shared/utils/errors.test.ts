import { describe, expect, it } from "vitest";
import { errorMessage } from "./errors";

describe("errorMessage", () => {
  it.each([
    ["the message of a command", "No such file", "No such file"],
    ["the message of an error", new Error("Offline"), "Offline"],
    ["nothing of an empty message", new Error(""), undefined],
    ["nothing of anything else", { code: 3 }, undefined],
    ["nothing without an error", null, undefined],
  ])("tells %s", (_, error, message) => {
    expect(errorMessage(error)).toBe(message);
  });
});
