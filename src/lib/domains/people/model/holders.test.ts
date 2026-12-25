import { describe, expect, it } from "vitest";
import { createFindHolders } from "./holders";
import type { Held } from "./types";

const mona = { id: "n-mona", isMe: true, githubLogin: "mona" };
const zoe = { id: "n-zoe", isMe: false, githubLogin: "zoe-m" };
const ines = { id: "n-ines", isMe: false, githubLogin: null };

const inNotion = (
  people: string[] | null,
  assignee: string | null = null,
): Held => ({ assignee, isSynced: true, people });
const regular = (assignee: string | null = null): Held => ({
  assignee,
  isSynced: false,
  people: null,
});

describe("createFindHolders", () => {
  const find = createFindHolders([mona, zoe, ines], true);

  it("gives a synced ticket to its people", () => {
    expect(find(inNotion(["n-zoe", "n-tom", "n-ines"]))).toEqual([zoe, ines]);
  });

  it("gives a ticket to its assignee too, once", () => {
    expect(find(regular("zoe-m"))).toEqual([zoe]);
    expect(find(inNotion(["n-zoe"], "zoe-m"))).toEqual([zoe]);
    expect(find(inNotion(["n-ines"], "zoe-m"))).toEqual([ines, zoe]);
    expect(find(inNotion(null, "zoe-m"))).toEqual([zoe]);
  });

  it("tells why nobody of the team has it", () => {
    expect(find(inNotion(["n-tom"]))).toBe("others");
    expect(find(regular("tom"))).toBe("others");
    expect(find(inNotion([]))).toBe("nobody");
    expect(find(regular())).toBe("nobody");
    expect(find(inNotion(null))).toBe("unknown");
    expect(find(inNotion(null, "tom"))).toBe("unknown");
  });

  it("gives the regular tickets to the user without a team", () => {
    const findAlone = createFindHolders([zoe, mona], false);
    expect(findAlone(regular())).toEqual([mona]);
    expect(findAlone(inNotion([]))).toBe("nobody");
    expect(createFindHolders([zoe], false)(regular())).toBe("nobody");
  });
});
