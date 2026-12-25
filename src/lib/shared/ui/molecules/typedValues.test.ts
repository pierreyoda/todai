import { describe, expect, it } from "vitest";
import {
  formatDuration,
  formatTime,
  parseDuration,
  parseNumber,
  parseTime,
  stepValue,
} from "./typedValues";

describe("stepValue", () => {
  it("moves by steps, without errors of rounding", () => {
    expect(stepValue(2, 1, { step: 1 })).toBe(3);
    expect(stepValue(0.2, 1, { step: 0.1 })).toBe(0.3);
    expect(stepValue(20, -10, { step: 1 })).toBe(10);
    expect(stepValue(-1, -1, { step: 2 })).toBe(-2);
  });

  it("goes to the next step from a value between two", () => {
    expect(stepValue(607, 1, { step: 15 })).toBe(615);
    expect(stepValue(607, -1, { step: 15 })).toBe(600);
    expect(stepValue(4, 1, { min: 1, step: 5 })).toBe(6);
  });

  it("stays within the limits", () => {
    expect(stepValue(10, 1, { max: 10, step: 1 })).toBe(10);
    expect(stepValue(8, 10, { max: 10, step: 1 })).toBe(10);
    expect(stepValue(3, -10, { min: 1, step: 1 })).toBe(1);
    expect(stepValue(1425, 1, { min: 0, max: 1439, step: 15 })).toBe(1425);
    expect(stepValue(1439, 1, { min: 0, max: 1439, step: 15 })).toBe(1439);
  });

  it("starts from 0, or from the closest limit", () => {
    expect(stepValue(null, 1, { step: 1 })).toBe(0);
    expect(stepValue(null, 1, { min: 5, step: 1 })).toBe(5);
    expect(stepValue(null, -1, { max: -2, step: 1 })).toBe(-2);
  });
});

describe("parseNumber", () => {
  it.each([
    ["12", 12],
    [" -1,5 ", -1.5],
    ["1 200", 1200],
    [".5", 0.5],
    ["", null],
    ["-", null],
    ["12px", null],
    ["1.2.3", null],
  ])("reads %j", (text, expected) => {
    expect(parseNumber(text)).toBe(expected);
  });
});

describe("parseTime", () => {
  it.each([
    ["9", 540],
    ["9:30", 570],
    ["9h30", 570],
    ["9h", 540],
    ["930", 570],
    ["0930", 570],
    ["23:59", 1439],
    ["9:30 pm", 1290],
    ["12am", 0],
    ["12 p.m.", 720],
    ["24:00", null],
    ["9:60", null],
    ["13 pm", null],
    ["9:3", null],
    ["noon", null],
    ["", null],
  ])("reads %j", (text, expected) => {
    expect(parseTime(text)).toBe(expected);
  });

  it("is what formatTime writes", () => {
    expect(formatTime(545)).toBe("09:05");
    expect(parseTime(formatTime(545))).toBe(545);
  });
});

describe("durations", () => {
  const time = { units: ["h", "min"], hoursPerDay: 24 } as const;
  const work = { units: ["d", "h"], hoursPerDay: 7 } as const;

  it.each([
    ["1h30", 90],
    ["1h 30min", 90],
    ["1:30", 90],
    ["1,5 h", 90],
    ["45", 45],
    ["2 days", 2880],
    ["1 d 2", 1560],
    ["", null],
    ["soon", null],
    ["3 weeks", null],
  ])("reads %j", (text, expected) => {
    expect(parseDuration(text, time)).toBe(expected);
  });

  it("reads a number alone in the smallest unit, and days of work", () => {
    expect(parseDuration("3", work)).toBe(180);
    expect(parseDuration("1d", work)).toBe(420);
  });

  it("writes only the units needed", () => {
    expect(formatDuration(90, time)).toBe("1h 30min");
    expect(formatDuration(60, time)).toBe("1h");
    expect(formatDuration(0, time)).toBe("0min");
    expect(formatDuration(510, work)).toBe("1d 1.5h");
  });
});
