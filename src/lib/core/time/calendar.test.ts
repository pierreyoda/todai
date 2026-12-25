import { describe, expect, it } from "vitest";

import { calendar } from "./calendar";

describe("calendar", () => {
  it("gives the full weeks of the month of a day", () => {
    const month = calendar.monthOf("2026-10-15");
    expect(month?.title).toBe("October 2026");
    expect(month?.weeks).toHaveLength(5);
    expect(month?.weeks.every((week) => week.length === 7)).toBe(true);
    expect(month?.weeks[0][0]).toEqual({
      id: "2026-09-28",
      number: 28,
      label: "Monday, September 28, 2026",
      outside: true,
    });
    expect(month?.weeks[0][3]).toMatchObject({ number: 1, outside: false });
  });

  it("moves by days and by months, to an existing day", () => {
    expect(calendar.move("2026-12-31", { days: 1 })).toBe("2027-01-01");
    expect(calendar.move("2026-10-15", { months: -1 })).toBe("2026-09-15");
    expect(calendar.move("2026-01-31", { months: 1 })).toBe("2026-02-28");
    expect(calendar.move("2028-02-29", { months: -12 })).toBe("2027-02-28");
  });

  it("has neither days nor months out of the years 0000-9999", () => {
    expect(calendar.move("9999-12-31", { days: 1 })).toBeNull();
    expect(calendar.monthOf("9999-12-31")).toBeNull();
  });
});
