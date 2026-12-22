import { describe, expect, it } from "vitest";
import { ticketDepartures } from "./departures.svelte";

describe("ticketDepartures", () => {
  it("adds up those of each refresh until closed, by chantier", () => {
    ticketDepartures.add("a", { deleted: 1, kept: 0 });
    ticketDepartures.add("a", { deleted: 0, kept: 0 });
    ticketDepartures.add("a", { deleted: 1, kept: 2 });
    expect(ticketDepartures.of("a")).toEqual({ deleted: 2, kept: 2 });
    expect(ticketDepartures.of("b")).toEqual({ deleted: 0, kept: 0 });
    ticketDepartures.close("a");
    expect(ticketDepartures.of("a")).toEqual({ deleted: 0, kept: 0 });
  });
});
