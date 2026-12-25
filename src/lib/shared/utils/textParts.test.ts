import { describe, expect, it } from "vitest";
import { matchParts, textOf } from "./textParts";

/** With the matches in brackets. */
const marked = (text: string, query: string) =>
  matchParts(text, query)
    .map((part) => (part.match ? `[${part.text}]` : part.text))
    .join("");

describe("matchParts", () => {
  it("finds the words, whatever their case and their accents", () => {
    expect(marked("Repaint the lighthouse", "LIGHT")).toBe(
      "Repaint the [light]house",
    );
    expect(marked("Réunion à préparer", "reunion prepa")).toBe(
      "[Réunion] à [prépa]rer",
    );
    expect(marked("Re\u0301union", "reu")).toBe("[Re\u0301u]nion");
  });

  it("joins the matches that overlap or follow each other", () => {
    expect(marked("banana", "ana")).toBe("b[anana]");
    expect(marked("harbor", "har bor")).toBe("[harbor]");
  });

  it("matches nothing without a word", () => {
    expect(matchParts("Harbor", "  ")).toEqual([
      { text: "Harbor", match: false },
    ]);
    expect(matchParts("", "a")).toEqual([]);
  });

  it("keeps the whole text", () => {
    const text = "İstanbul 🚢 straße";
    expect(textOf(matchParts(text, "i ss"))).toBe(text);
  });
});
