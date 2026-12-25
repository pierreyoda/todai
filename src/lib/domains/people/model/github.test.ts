import { describe, expect, it } from "vitest";
import { linkOf, loginsFor } from "./github";

const zoe = { id: "zoe", isMe: false, githubLogin: null };
const suggestions = [{ personId: "zoe", login: "zoe-martin" }];

describe("linkOf", () => {
  it("tells the member that someone is", () => {
    const tom = { id: "tom", isMe: false, githubLogin: "tom" };
    expect(linkOf(tom, suggestions, "nora")).toEqual({
      kind: "linked",
      login: "tom",
    });
  });

  it("can't change who the user is", () => {
    const nora = { id: "nora", isMe: true, githubLogin: "nora" };
    expect(linkOf(nora, [], "nora")).toEqual({ kind: "me", login: "nora" });
    // Another member, picked by mistake
    expect(linkOf({ ...nora, githubLogin: "tom" }, [], "nora").kind).toBe(
      "linked",
    );
  });

  it("suggests a member, if there's one", () => {
    expect(linkOf(zoe, suggestions, "nora")).toEqual({
      kind: "suggested",
      login: "zoe-martin",
    });
    expect(linkOf(zoe, [], "nora")).toEqual({ kind: "none" });
  });
});

describe("loginsFor", () => {
  const logins = ["nora", "tom", "zoe-martin"];

  it("gives theirs and those that nobody else is", () => {
    const tom = { isMe: false, githubLogin: "tom" };
    expect(loginsFor(tom, [tom, zoe], logins, "nora")).toEqual(logins);
    expect(loginsFor(zoe, [tom, zoe], logins, "nora")).toEqual([
      "nora",
      "zoe-martin",
    ]);
  });

  it("keeps the user's for them, once they're there", () => {
    const nora = { isMe: true, githubLogin: null };
    expect(loginsFor(zoe, [nora, zoe], logins, "nora")).toEqual([
      "tom",
      "zoe-martin",
    ]);
  });
});
