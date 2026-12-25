import { describe, expect, it } from "vitest";
import { hasWords, markWords, matchParts, textOf } from "./textParts";

/** With the matches in brackets. */
const marked = (text: string, query: string) =>
  matchParts(text, query)
    .map((part) => (part.match ? `[${part.text}]` : part.text))
    .join("");

describe("markWords and hasWords", () => {
  const words = (text: string, query: string) =>
    markWords(text, query)
      .map(({ text, match }) => (match ? `[${text}]` : text))
      .join("");

  it("mark the words that start with those typed", () => {
    expect(words("Préparer l'événement", "evene prep")).toBe(
      "[Préparer] l'[événement]",
    );
    expect(words("Re\u0301union", "reu")).toBe("[Re\u0301union]");
    expect(words("Enlighten the lighthouse", "light")).toBe(
      "Enlighten the [lighthouse]",
    );
    expect(words("Harbor", " - ")).toBe("Harbor");
    expect(markWords("", "a")).toEqual([]);
  });

  it("find a text only if it has them all", () => {
    expect(hasWords("Offline mode", "mode off")).toBe(true);
    expect(hasWords("Offline mode", "line")).toBe(false);
    expect(hasWords("Offline mode", "offline modern")).toBe(false);
    expect(hasWords("Sprint 24", "sprint 2")).toBe(true);
  });
});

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
