import { QueryClient } from "@tanstack/svelte-query";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { workspaceDataKey } from "#shared/ipc/queryClient.ts";
import { followLocalChanges, teamKeys } from "./queries";

describe("followLocalChanges", () => {
  beforeEach(() => void vi.useFakeTimers());
  afterEach(() => void vi.useRealTimers());

  const following = () => {
    const client = new QueryClient();
    client.setQueryData(teamKeys.status(), null);
    const stop = followLocalChanges(client);
    const isRefreshed = () => {
      vi.runOnlyPendingTimers();
      return client.getQueryState(teamKeys.status())?.isInvalidated;
    };
    return { client, stop, isRefreshed };
  };

  it("refreshes the status when data of the workspace changes", () => {
    const { client, isRefreshed } = following();
    client.setQueryData([...workspaceDataKey, "tickets"], []);
    expect(isRefreshed()).toBe(true);
  });

  it("ignores its own data, and what isn't in the workspace", () => {
    const { client, isRefreshed } = following();
    client.setQueryData(teamKeys.members(), []);
    client.setQueryData(["workspaces"], []);
    expect(isRefreshed()).toBe(false);
  });

  it("stops when asked", () => {
    const { client, stop, isRefreshed } = following();
    client.setQueryData([...workspaceDataKey, "tickets"], []);
    stop();
    expect(isRefreshed()).toBe(false);
  });
});
