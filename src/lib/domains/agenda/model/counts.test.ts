import { describe, expect, it } from "vitest";

import { formatMatchCounts, formatTicketCounts } from "./counts";

describe("formatTicketCounts", () => {
  it.each([
    [5, 3, "5 tickets · 3 done"],
    [1, 0, "1 ticket · 0 done"],
    [0, 0, "0 tickets · 0 done"],
  ])(
    "formats %i tickets with %i done as %j",
    (count, completedCount, label) => {
      expect(formatTicketCounts(count, completedCount)).toBe(label);
    },
  );
});

describe("formatMatchCounts", () => {
  it.each([
    [5, 1, "5 tickets · 1 note"],
    [1, 2, "1 ticket · 2 notes"],
    [3, 0, "3 tickets"],
    [0, 1, "1 note"],
  ])(
    "formats %i tickets and %i notes as %j",
    (ticketCount, noteCount, label) => {
      expect(formatMatchCounts(ticketCount, noteCount)).toBe(label);
    },
  );
});
