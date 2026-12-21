import { describe, expect, it } from "vitest";

import type { Day } from "#core/time";
import {
  type CalendarSearchResults,
  hasSearchWords,
  parseExcerpt,
  parseMarkedText,
  toCalendarMatches,
} from "./search";

/** `{` and `}` stand for the backend's markers around matched words. */
const marked = (text: string) =>
  text.replaceAll("{", "\u0002").replaceAll("}", "\u0003");

describe("hasSearchWords", () => {
  it.each(["a", "rep", " report ", "Événement", "123", "pr-123", "日本"])(
    "searches %j",
    (query) => {
      expect(hasSearchWords(query)).toBe(true);
    },
  );

  it.each(["", "   ", "-", '"', "* -", "🙂"])("doesn't search %j", (query) => {
    expect(hasSearchWords(query)).toBe(false);
  });
});

describe("parseMarkedText", () => {
  it("splits a text at its matched words", () => {
    expect(parseMarkedText(marked("Send the {report} on {Friday}"))).toEqual([
      { text: "Send the ", match: false },
      { text: "report", match: true },
      { text: " on ", match: false },
      { text: "Friday", match: true },
    ]);
  });

  it("keeps a text without matches whole", () => {
    expect(parseMarkedText("Call the bank")).toEqual([
      { text: "Call the bank", match: false },
    ]);
    expect(parseMarkedText("")).toEqual([]);
  });

  it("merges the matched words next to each other", () => {
    expect(parseMarkedText(marked("{PR}{-123} merged"))).toEqual([
      { text: "PR-123", match: true },
      { text: " merged", match: false },
    ]);
  });

  it("keeps accents and emoji as they are", () => {
    expect(parseMarkedText(marked("🎉 {Événement} prévu"))).toEqual([
      { text: "🎉 ", match: false },
      { text: "Événement", match: true },
      { text: " prévu", match: false },
    ]);
  });
});

describe("parseExcerpt", () => {
  const text = (excerpt: string) =>
    parseExcerpt(marked(excerpt))
      .map((part) => (part.match ? `{${part.text}}` : part.text))
      .join("");

  it("reads Markdown as a line of plain text", () => {
    expect(text("# Retro\n\nThe *{deployment}* went **well**")).toBe(
      "Retro · The {deployment} went well",
    );
  });

  it("drops the markers of list items, tasks and quotes", () => {
    expect(
      text("- [ ] Call {Anna}\n- [x] Book\n  * Nested\n1. First\n> Quoted"),
    ).toBe("Call {Anna} · Book · Nested · First · Quoted");
  });

  it("keeps the ellipses of a cut excerpt", () => {
    expect(text("…the {budget} for\nnext year…")).toBe(
      "…the {budget} for · next year…",
    );
  });

  it("has no separator at its ends", () => {
    expect(text("\n{Plan}\n\n")).toBe("{Plan}");
  });

  it("keeps underscores and code's text", () => {
    expect(text("Rename `{snake_case}` vars")).toBe("Rename {snake_case} vars");
  });
});

describe("toCalendarMatches", () => {
  const results: CalendarSearchResults = {
    tickets: [
      {
        id: "a",
        day: "2026-10-10" as Day,
        title: marked("{Plan}"),
        excerpt: null,
      },
      {
        id: "b",
        day: "2026-09-01" as Day,
        title: "Budget",
        excerpt: marked("The {plan}"),
      },
      {
        id: "c",
        day: "2026-10-02" as Day,
        title: marked("{Plan} B"),
        excerpt: null,
      },
    ],
    notes: [
      { day: "2026-11-30" as Day, excerpt: marked("{Plan}") },
      { day: "2026-10-10" as Day, excerpt: marked("# {Plan}") },
    ],
    truncated: true,
  };

  it("lists the months having matches, most recent first, with their counts", () => {
    expect(toCalendarMatches(results).months).toEqual([
      { month: "2026-11", ticketCount: 0, noteCount: 1 },
      { month: "2026-10", ticketCount: 2, noteCount: 1 },
      { month: "2026-09", ticketCount: 1, noteCount: 0 },
    ]);
  });

  it("has the tickets' titles and excerpts, and the notes' excerpts", () => {
    const matches = toCalendarMatches(results);
    expect(matches.tickets.get("a")).toEqual({
      title: [{ text: "Plan", match: true }],
      excerpt: null,
    });
    expect(matches.tickets.get("b")).toEqual({
      title: [{ text: "Budget", match: false }],
      excerpt: [
        { text: "The ", match: false },
        { text: "plan", match: true },
      ],
    });
    expect(matches.notes.get("2026-10-10" as Day)).toEqual([
      { text: "Plan", match: true },
    ]);
    expect(matches.truncated).toBe(true);
  });

  it("keeps the tickets without a day apart from the months", () => {
    const matches = toCalendarMatches({
      ...results,
      tickets: [
        { id: "d", day: null, title: marked("{Plan} C"), excerpt: null },
        ...results.tickets,
      ],
    });
    expect(matches.withoutDay).toEqual(["d"]);
    expect(matches.tickets.has("d")).toBe(true);
    expect(matches.months).toEqual(toCalendarMatches(results).months);
  });

  it("has no months without matches", () => {
    expect(
      toCalendarMatches({ tickets: [], notes: [], truncated: false }).months,
    ).toEqual([]);
  });
});
